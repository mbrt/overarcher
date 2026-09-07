#[path = "wire/records.rs"]
pub mod schema;
pub mod api {
    pub struct Request { pub record: crate::schema::Record }
}
#[cfg_attr(any(), path = "alternate.rs")]
pub mod conditional;
