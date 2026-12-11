//! Deterministic revision identity for canonical application data.

use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fmt, str::FromStr};

const MAX_NAME_BYTES: usize = 128;
const MAX_CANONICAL_BYTES: usize = 1024 * 1024;
const MAX_ADDITIONAL_PARENTS: usize = 7;
const MAX_DEPENDENCIES: usize = 8;

/// SHA-256 identity of an immutable revision intent.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RevisionId([u8; 32]);

impl fmt::Display for RevisionId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl FromStr for RevisionId {
    type Err = IdentityError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let bytes = value.as_bytes();
        if bytes.len() != 64 {
            return Err(IdentityError::Encoding);
        }

        let mut digest = [0; 32];
        for (index, pair) in bytes.chunks_exact(2).enumerate() {
            let high = hex_digit(pair[0]).ok_or(IdentityError::Encoding)?;
            let low = hex_digit(pair[1]).ok_or(IdentityError::Encoding)?;
            digest[index] = (high << 4) | low;
        }
        Ok(Self(digest))
    }
}

fn hex_digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        _ => None,
    }
}

/// Rejection of a malformed or oversized revision identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum IdentityError {
    /// A space or operation name is invalid.
    #[error("invalid revision space or operation name")]
    Name,
    /// The textual digest is not canonical lower-case hexadecimal.
    #[error("invalid revision identifier encoding")]
    Encoding,
    /// The first parent or additional parent set is invalid.
    #[error("invalid revision parents")]
    Parents,
    /// The target space was also supplied as a source dependency.
    #[error("the target space cannot be a revision dependency")]
    SelfDependency,
    /// The intent exceeds a supported structural bound.
    #[error("revision intent exceeds its size limits")]
    Capacity,
}

/// Data that contributes to a revision identifier.
///
/// The expected head is the first parent. Remaining parents are an unordered set.
/// A source dependency with no identifier requires that space to have no head.
#[derive(Debug)]
pub struct RevisionIntent<'a> {
    /// Storage namespace of the revision.
    pub space: &'a str,
    /// Operation key scoped to this space.
    pub operation: &'a str,
    /// Exact expected head of the target space.
    pub base: Option<RevisionId>,
    /// Additional parents of an explicitly resolved merge.
    pub merge_parents: &'a [RevisionId],
    /// Exact expected heads of other spaces, ordered by name.
    pub dependencies: &'a BTreeMap<String, Option<RevisionId>>,
    /// Changes encoded canonically by the caller.
    pub canonical_changes: &'a [u8],
}

impl RevisionIntent<'_> {
    /// Computes the versioned identity without opening a database.
    ///
    /// # Errors
    ///
    /// Rejects invalid names, structural bounds, duplicate parents and a dependency
    /// on the target space. Storage is responsible for verifying referenced revisions.
    pub fn identify(&self) -> Result<RevisionId, IdentityError> {
        if !valid_name(self.space) || !valid_name(self.operation) {
            return Err(IdentityError::Name);
        }
        if self.merge_parents.len() > MAX_ADDITIONAL_PARENTS
            || self.dependencies.len() > MAX_DEPENDENCIES
            || self.canonical_changes.len() > MAX_CANONICAL_BYTES
        {
            return Err(IdentityError::Capacity);
        }
        if self.dependencies.contains_key(self.space) {
            return Err(IdentityError::SelfDependency);
        }

        let mut merge_parents = self.merge_parents.to_vec();
        merge_parents.sort_unstable();
        if (!merge_parents.is_empty() && self.base.is_none())
            || self
                .base
                .is_some_and(|base| merge_parents.binary_search(&base).is_ok())
            || merge_parents.windows(2).any(|pair| pair[0] == pair[1])
        {
            return Err(IdentityError::Parents);
        }

        let mut digest = Sha256::new();
        frame(&mut digest, b"zixcel-graph/revision/1");
        frame(&mut digest, self.space.as_bytes());
        frame(&mut digest, self.operation.as_bytes());
        optional_id(&mut digest, self.base);
        digest.update((merge_parents.len() as u64).to_be_bytes());
        for parent in merge_parents {
            digest.update(parent.0);
        }
        digest.update((self.dependencies.len() as u64).to_be_bytes());
        for (space, expected) in self.dependencies {
            if !valid_name(space) {
                return Err(IdentityError::Name);
            }
            frame(&mut digest, space.as_bytes());
            optional_id(&mut digest, *expected);
        }
        frame(&mut digest, self.canonical_changes);
        Ok(RevisionId(digest.finalize().into()))
    }
}

fn valid_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_NAME_BYTES
        && value.bytes().all(|byte| {
            byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'/' | b':')
        })
}

fn frame(digest: &mut Sha256, bytes: &[u8]) {
    digest.update((bytes.len() as u64).to_be_bytes());
    digest.update(bytes);
}

fn optional_id(digest: &mut Sha256, id: Option<RevisionId>) {
    if let Some(id) = id {
        digest.update([1]);
        digest.update(id.0);
    } else {
        digest.update([0]);
    }
}
