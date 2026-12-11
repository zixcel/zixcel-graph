use lbug::{Connection, Database, Value};
use std::{collections::BTreeMap, error::Error, io};
use zixcel_graph::revision::{RevisionId, RevisionIntent};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Debug, PartialEq, Eq)]
enum Publication {
    Committed(RevisionId),
    Replayed(RevisionId),
    OperationConflict,
    HeadConflict,
    DependencyConflict,
}

struct Store {
    db: Database,
}

impl Store {
    fn memory() -> Result<Self> {
        let db = Database::in_memory(super::config())?;
        let connection = Connection::new(&db)?;
        for ddl in [
            "CREATE NODE TABLE Vertex(key STRING, payload STRING, PRIMARY KEY(key))",
            "CREATE NODE TABLE Head(space STRING, revision STRING, PRIMARY KEY(space))",
            "CREATE NODE TABLE Revision(operation_key STRING, space STRING, id STRING, base STRING, changes STRING, PRIMARY KEY(operation_key))",
        ] {
            connection.query(ddl)?;
        }
        drop(connection);
        Ok(Self { db })
    }

    fn publish(
        &self,
        space: &str,
        operation: &str,
        base: Option<RevisionId>,
        dependencies: &BTreeMap<String, Option<RevisionId>>,
        changes: &BTreeMap<&str, &str>,
    ) -> Result<Publication> {
        let canonical = serde_json::to_string(changes)?;
        let id = RevisionIntent {
            space,
            operation,
            base,
            merge_parents: &[],
            dependencies,
            canonical_changes: canonical.as_bytes(),
        }
        .identify()?;

        let connection = Connection::new(&self.db)?;
        connection.query("BEGIN TRANSACTION")?;
        let op_key = scoped_key(space, operation);
        let outcome = Self::apply(
            &connection, space, base, dependencies, changes, canonical, id, &op_key,
        );
        match outcome {
            Ok(value @ Publication::Committed(_)) => {
                connection.query("COMMIT")?;
                Ok(value)
            }
            Ok(value) => {
                connection.query("ROLLBACK")?;
                Ok(value)
            }
            Err(error) => {
                // A rejected query may already have aborted the transaction.
                // Dropping this dedicated connection also releases it.
                let _ = connection.query("ROLLBACK");
                Err(error)
            }
        }
    }

    fn apply(
        connection: &Connection<'_>,
        space: &str,
        base: Option<RevisionId>,
        dependencies: &BTreeMap<String, Option<RevisionId>>,
        changes: &BTreeMap<&str, &str>,
        canonical: String,
        id: RevisionId,
        op_key: &str,
    ) -> Result<Publication> {
        if let Some(prior) = lookup(
            connection,
            "MATCH (r:Revision {operation_key: $key}) RETURN r.id",
            op_key,
        )? {
            return Ok(if prior.parse::<RevisionId>()? == id {
                Publication::Replayed(id)
            } else {
                Publication::OperationConflict
            });
        }
        if head(connection, space)? != base {
            return Ok(Publication::HeadConflict);
        }
        for (source, expected) in dependencies {
            if head(connection, source)? != *expected {
                return Ok(Publication::DependencyConflict);
            }
        }
        let mut put = connection.prepare(
            "MERGE (v:Vertex {key: $key}) SET v.payload = $payload",
        )?;
        for (key, payload) in changes {
            connection.execute(
                &mut put,
                vec![
                    ("key", Value::String(scoped_key(space, key))),
                    ("payload", Value::String((*payload).into())),
                ],
            )?;
        }
        let mut revision = connection.prepare(
            "CREATE (:Revision {operation_key: $key, space: $space, id: $id, base: $base, changes: $changes})",
        )?;
        connection.execute(
            &mut revision,
            vec![
                ("key", Value::String(op_key.into())),
                ("space", Value::String(space.into())),
                ("id", Value::String(id.to_string())),
                ("base", Value::String(base.map_or_else(String::new, |value| value.to_string()))),
                ("changes", Value::String(canonical)),
            ],
        )?;
        let mut advance = connection.prepare(
            "MERGE (h:Head {space: $space}) SET h.revision = $id",
        )?;
        connection.execute(
            &mut advance,
            vec![
                ("space", Value::String(space.into())),
                ("id", Value::String(id.to_string())),
            ],
        )?;
        Ok(Publication::Committed(id))
    }

    fn vertex(&self, space: &str, key: &str) -> Result<Option<String>> {
        lookup(
            &Connection::new(&self.db)?,
            "MATCH (v:Vertex {key: $key}) RETURN v.payload",
            &scoped_key(space, key),
        )
    }
}

fn lookup(connection: &Connection<'_>, query: &str, key: &str) -> Result<Option<String>> {
    let mut statement = connection.prepare(query)?;
    let mut result = connection.execute(
        &mut statement,
        vec![("key", Value::String(key.into()))],
    )?;
    let row = result.next().transpose()?;
    match row.as_deref() {
        None => Ok(None),
        Some([Value::String(value)]) => Ok(Some(value.clone())),
        _ => Err(io::Error::other("invalid persisted row").into()),
    }
}

fn head(connection: &Connection<'_>, space: &str) -> Result<Option<RevisionId>> {
    Ok(lookup(
        connection,
        "MATCH (h:Head {space: $key}) RETURN h.revision",
        space,
    )?
    .map(|value| value.parse())
    .transpose()?)
}

fn scoped_key(space: &str, key: &str) -> String {
    format!("{}:{space}{key}", space.len())
}

pub(super) fn exercise() -> Result<()> {
    let store = Store::memory()?;
    let none = BTreeMap::new();
    let changes = BTreeMap::from([("node", "original")]);
    let Publication::Committed(source) = store.publish("source", "one", None, &none, &changes)?
    else {
        return Err(io::Error::other("source commit refused").into());
    };
    let dependencies = BTreeMap::from([(String::from("source"), Some(source))]);
    let Publication::Committed(target) =
        store.publish("target", "one", None, &dependencies, &changes)?
    else {
        return Err(io::Error::other("target commit refused").into());
    };
    assert!(matches!(
        store.publish("source", "two", Some(source), &none, &BTreeMap::from([("node", "new")]))?,
        Publication::Committed(_)
    ));
    assert_eq!(
        store.publish("target", "one", None, &dependencies, &changes)?,
        Publication::Replayed(target)
    );
    assert_eq!(
        store.publish("target", "two", Some(target), &dependencies, &BTreeMap::from([("node", "bad")]))?,
        Publication::DependencyConflict
    );
    assert_eq!(
        store.publish("target", "two", None, &none, &changes)?,
        Publication::HeadConflict
    );
    assert_eq!(
        store.publish("target", "one", None, &none, &changes)?,
        Publication::OperationConflict
    );
    assert_eq!(store.vertex("source", "node")?.as_deref(), Some("new"));
    assert_eq!(store.vertex("target", "node")?.as_deref(), Some("original"));
    println!("atomic graph publication, CAS, dependency conflict and exact replay passed");
    Ok(())
}
