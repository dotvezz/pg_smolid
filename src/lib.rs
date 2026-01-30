use pgrx::prelude::extension_sql;
use pgrx::prelude::pg_extern;
use pgrx::prelude::PostgresType;
use pgrx::{InOutFuncs, StringInfo};

use std::str::FromStr;

use smolid::Smolid as ExternalSmolid;
use std::ffi::CStr;

use serde::Deserializer;

::pgrx::pg_module_magic!(name, version);

#[derive(PostgresType)]
#[repr(transparent)]
#[inoutfuncs]
pub struct Smolid {
    id: ExternalSmolid,
}

impl Clone for Smolid {
    fn clone(&self) -> Self {
        Smolid {
            id: ExternalSmolid::from_str(&self.id.to_string()).unwrap(),
        }
    }
}

impl std::fmt::Debug for Smolid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Smolid({})", self.id.to_string())
    }
}

impl std::fmt::Display for Smolid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.id.to_string())
    }
}

impl PartialEq for Smolid {
    fn eq(&self, other: &Self) -> bool {
        self.id.to_u64() == other.id.to_u64()
    }
}

impl Eq for Smolid {}

impl FromStr for Smolid {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        ExternalSmolid::from_str(s).map(|id| Smolid { id })
    }
}

impl PartialOrd for Smolid {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Smolid {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.id.to_u64().cmp(&other.id.to_u64())
    }
}

impl std::hash::Hash for Smolid {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.to_u64().hash(state);
    }
}

impl serde::Serialize for Smolid {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.id.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for Smolid {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        ExternalSmolid::from_str(&s)
            .map(|id| Smolid { id })
            .map_err(serde::de::Error::custom)
    }
}

impl InOutFuncs for Smolid {
    fn input(input: &CStr) -> Self {
        let s = input.to_str().expect("Invalid UTF-8 string");
        Smolid {
            id: ExternalSmolid::from_str(s).expect("Invalid smolid format"),
        }
    }

    fn output(&self, buffer: &mut StringInfo) {
        buffer.push_str(&self.id.to_string());
    }
}

#[pg_extern(parallel_safe)]
fn smolid() -> Smolid {
    Smolid {
        id: ExternalSmolid::new(),
    }
}

#[pg_extern(parallel_safe)]
fn smolid_with_type(typ: i32) -> Result<Smolid, String> {
    ExternalSmolid::new_with_type(typ as u16).map(|id| Smolid { id })
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_to_bigint(s: Smolid) -> i64 {
    s.id.to_u64() as i64
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_to_text(s: Smolid) -> String {
    s.id.to_string()
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_type(s: Smolid) -> Option<i16> {
    s.id.get_type().map(|t| t as i16)
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_version(s: Smolid) -> i16 {
    s.id.version() as i16
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_eq(s1: Smolid, s2: Smolid) -> bool {
    s1 == s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_ne(s1: Smolid, s2: Smolid) -> bool {
    s1 != s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_lt(s1: Smolid, s2: Smolid) -> bool {
    s1 < s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_le(s1: Smolid, s2: Smolid) -> bool {
    s1 <= s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_gt(s1: Smolid, s2: Smolid) -> bool {
    s1 > s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_ge(s1: Smolid, s2: Smolid) -> bool {
    s1 >= s2
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_cmp(s1: Smolid, s2: Smolid) -> i32 {
    s1.cmp(&s2) as i32
}

#[pg_extern(immutable, parallel_safe)]
fn smolid_hash(s: Smolid) -> i32 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut hasher);
    hasher.finish() as i32
}

extension_sql!(
    r#"
    CREATE OPERATOR < (
        PROCEDURE = smolid_lt,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = >,
        NEGATOR = >=,
        RESTRICT = scalarltsel,
        JOIN = scalarltjoinsel
    );
    CREATE OPERATOR <= (
        PROCEDURE = smolid_le,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = >=,
        NEGATOR = >,
        RESTRICT = scalarltsel,
        JOIN = scalarltjoinsel
    );
    CREATE OPERATOR = (
        PROCEDURE = smolid_eq,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = =,
        NEGATOR = <>,
        RESTRICT = eqsel,
        JOIN = eqjoinsel,
        HASHES, MERGES
    );
    CREATE OPERATOR >= (
        PROCEDURE = smolid_ge,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = <=,
        NEGATOR = <,
        RESTRICT = scalargtsel,
        JOIN = scalargtjoinsel
    );
    CREATE OPERATOR > (
        PROCEDURE = smolid_gt,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = <,
        NEGATOR = <=,
        RESTRICT = scalargtsel,
        JOIN = scalargtjoinsel
    );
    CREATE OPERATOR <> (
        PROCEDURE = smolid_ne,
        LEFTARG = smolid,
        RIGHTARG = smolid,
        COMMUTATOR = <>,
        NEGATOR = =,
        RESTRICT = neqsel,
        JOIN = neqjoinsel
    );

    CREATE OPERATOR FAMILY smolid_btree_ops USING btree;
    CREATE OPERATOR CLASS smolid_btree_ops DEFAULT FOR TYPE smolid USING btree FAMILY smolid_btree_ops AS
        OPERATOR 1 < (smolid, smolid),
        OPERATOR 2 <= (smolid, smolid),
        OPERATOR 3 = (smolid, smolid),
        OPERATOR 4 >= (smolid, smolid),
        OPERATOR 5 > (smolid, smolid),
        FUNCTION 1 smolid_cmp(smolid, smolid);

    CREATE OPERATOR FAMILY smolid_hash_ops USING hash;
    CREATE OPERATOR CLASS smolid_hash_ops DEFAULT FOR TYPE smolid USING hash FAMILY smolid_hash_ops AS
        OPERATOR 1 = (smolid, smolid),
        FUNCTION 1 smolid_hash(smolid);
    "#,
    name = "smolid_comparison_ops",
    requires = [smolid_eq, smolid_ne, smolid_lt, smolid_le, smolid_gt, smolid_ge, smolid_cmp, smolid_hash]
);

extension_sql!(
    r#"
    create cast (smolid as bigint) with function smolid_to_bigint(smolid) as implicit;
    create cast (smolid as text) with function smolid_to_text(smolid) as implicit;
    "#,
    name = "smolid_casts",
    requires = [smolid_to_bigint, smolid_to_text]
);

#[cfg(any(test, feature = "pg_test"))]
#[pgrx::prelude::pg_schema]
mod tests {
use crate::Smolid;
    use pgrx::datum::DatumWithOid;
    use pgrx::prelude::*;
    use std::str::FromStr;

    #[pg_test]
    fn test_smolid_casts() {
        let s = crate::smolid();
        let n = s.id.to_u64() as i64;

        let n_from_s: i64 = Spi::get_one_with_args("SELECT $1::bigint", &[DatumWithOid::from(s)])
            .expect("SQL failed")
            .expect("Result was null");
        assert_eq!(n, n_from_s);
    }

    #[pg_test]
    fn test_smolid_comparison() {
        let s1 = Smolid::from_str("ap34i6dbeomqm").unwrap();
        let s2 = Smolid::from_str("ap35bujevjc3e").unwrap();

        assert!(s1 < s2);
        assert!(s1 <= s2);
        assert!(s2 > s1);
        assert!(s2 >= s1);
        assert!(s1 != s2);
        assert_eq!(s1, s1);

        let is_lt: bool = Spi::get_one_with_args("SELECT $1 < $2", &[DatumWithOid::from(s1.clone()), DatumWithOid::from(s2.clone())])
            .unwrap().unwrap();
        assert!(is_lt);

        let is_gt: bool = Spi::get_one_with_args("SELECT $1 > $2", &[DatumWithOid::from(s1.clone()), DatumWithOid::from(s2.clone())])
            .unwrap().unwrap();
        assert!(!is_gt);

        let is_eq: bool = Spi::get_one_with_args("SELECT $1 = $2", &[DatumWithOid::from(s1.clone()), DatumWithOid::from(s1.clone())])
            .unwrap().unwrap();
        assert!(is_eq);
    }

    #[pg_test]
    fn test_smolid_btree() {
        Spi::run("CREATE TABLE test_btree (id smolid)").unwrap();
        let s1 = Smolid::from_str("ap34i6dbeomqm").unwrap();
        let s2 = Smolid::from_str("ap34i6dbeomqn").unwrap();

        Spi::run(&format!("INSERT INTO test_btree (id) VALUES ('{}'), ('{}')", s2, s1)).unwrap();

        let sorted: Vec<Smolid> = Spi::connect(|client| {
            client.select("SELECT id FROM test_btree ORDER BY id", None, &[])
                .expect("Select failed")
                .map(|r| r.get_datum_by_ordinal(1).unwrap().value::<Smolid>().unwrap().unwrap())
                .collect()
        });

        assert_eq!(sorted.len(), 2);
        assert_eq!(sorted[0], s1);
        assert_eq!(sorted[1], s2);
    }

    #[pg_test]
    fn test_smolid_hash() {
        Spi::run("CREATE TABLE test_hash (id smolid)").unwrap();
        let s1 = Smolid::from_str("ap34i6dbeomqo").unwrap();
        Spi::run(&format!("INSERT INTO test_hash (id) VALUES ('{}')", s1)).unwrap();

        let exists: bool = Spi::get_one_with_args("SELECT EXISTS(SELECT 1 FROM test_hash WHERE id = $1)", &[DatumWithOid::from(s1)])
            .unwrap().unwrap();
        assert!(exists);
    }
}

#[cfg(test)]
pub mod pg_test {
    pub fn setup(_options: Vec<&str>) {
        // perform one-off initialization when the pg_test framework starts
    }

    #[must_use]
    pub fn postgresql_conf_options() -> Vec<&'static str> {
        // return any postgresql.conf settings that are required for your tests
        vec![]
    }
}
