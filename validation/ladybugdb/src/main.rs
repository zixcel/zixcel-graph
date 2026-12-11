mod publication;
mod recovery;

use lbug::{Connection, Database, SystemConfig, Value};
use std::{error::Error, io, path::PathBuf};

fn count(connection: &Connection<'_>, query: &str) -> Result<i64, Box<dyn Error>> {
    let mut result = connection.query(query)?;
    let row = result
        .next()
        .ok_or_else(|| io::Error::other("expected aggregate row"))??;
    match row.as_slice() {
        [Value::Int64(value)] => Ok(*value),
        other => Err(io::Error::other(format!("unexpected aggregate: {other:?}")).into()),
    }
}

fn config() -> SystemConfig {
    SystemConfig::default()
        .enable_multi_writes(false)
        .buffer_pool_size(128 * 1024 * 1024)
        .max_num_threads(2)
        .throw_on_wal_replay_failure(true)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(
        args.next()
            .ok_or_else(|| io::Error::other("expected a fresh database path"))?,
    );
    if let Some(mode) = args.next() {
        return recovery::child(&path, mode == "committed");
    }
    assert!(!path.exists());
    {
        let db = Database::new(&path, config())?;
        let writer = Connection::new(&db)?;
        let other = Connection::new(&db)?;
        writer.query("CREATE NODE TABLE Vertex(id STRING, PRIMARY KEY(id))")?;
        writer.query("CREATE NODE TABLE Revision(id STRING, PRIMARY KEY(id))")?;
        writer.query("CREATE REL TABLE Link(FROM Vertex TO Vertex, edge_id STRING)")?;
        writer.query("CREATE CONSTRAINT link_identity FOR ()-[edge:Link]-() REQUIRE edge.edge_id IS UNIQUE")?;
        writer.query("BEGIN TRANSACTION")?;
        let mut insert = writer.prepare("CREATE (:Vertex {id: $id})")?;
        for id in ["a", "b", "c"] {
            writer.execute(&mut insert, vec![("id", Value::String(id.into()))])?;
        }
        writer.query("MATCH (a:Vertex {id: 'a'}), (b:Vertex {id: 'b'}), (c:Vertex {id: 'c'}) CREATE (a)-[:Link {edge_id: 'ab'}]->(b), (b)-[:Link {edge_id: 'bc'}]->(c)")?;
        writer.query("CREATE (:Revision {id: 'committed'})")?;
        assert!(other.query("BEGIN TRANSACTION").is_err());
        assert_eq!(count(&other, "MATCH (v:Vertex) RETURN count(v)")?, 0);
        assert_eq!(count(&other, "MATCH (r:Revision) RETURN count(r)")?, 0);
        writer.query("COMMIT")?;
        assert!(
            writer
                .query("MATCH (a:Vertex {id: 'a'}), (c:Vertex {id: 'c'}) CREATE (a)-[:Link {edge_id: 'ab'}]->(c)")
                .is_err()
        );

        writer.query("BEGIN TRANSACTION")?;
        writer.query("CREATE (:Vertex {id: 'discarded'})")?;
        writer.query("CREATE (:Revision {id: 'discarded'})")?;
        writer.query("ROLLBACK")?;
    }
    let db = Database::new(&path, config().read_only(true))?;
    let reader = Connection::new(&db)?;
    assert_eq!(count(&reader, "MATCH (v:Vertex) RETURN count(v)")?, 3);
    assert_eq!(count(&reader, "MATCH (r:Revision {id: 'committed'}) RETURN count(r)")?, 1);
    assert_eq!(count(&reader, "MATCH (r:Revision {id: 'discarded'}) RETURN count(r)")?, 0);
    assert_eq!(count(&reader, "MATCH (:Vertex {id: 'a'})-[:Link*2..2]->(:Vertex {id: 'c'}) RETURN count(*)")?, 1);
    println!("native transaction visibility, rollback, reopen and two-hop traversal passed");
    publication::exercise()?;
    recovery::exercise(&path)
}
