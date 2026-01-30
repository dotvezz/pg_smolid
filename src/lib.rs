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

#[pg_extern]
fn smolid() -> Smolid {
    Smolid {
        id: ExternalSmolid::new(),
    }
}

#[pg_extern]
fn smolid_with_type(typ: i32) -> Result<Smolid, String> {
    ExternalSmolid::new_with_type(typ as u16).map(|id| Smolid { id })
}

#[pg_extern]
fn smolid_to_bigint(s: Smolid) -> i64 {
    s.id.to_u64() as i64
}

#[pg_extern]
fn smolid_to_text(s: Smolid) -> String {
    s.id.to_string()
}

#[pg_extern]
fn smolid_type(s: Smolid) -> Option<i16> {
    s.id.get_type().map(|t| t as i16)
}

#[pg_extern]
fn smolid_version(s: Smolid) -> i16 {
    s.id.version() as i16
}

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
