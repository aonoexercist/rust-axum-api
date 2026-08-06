pub use sea_orm_migration::prelude::*;

mod m20260806_022120_create_users_table;
mod m20260806_120000_create_students_table;
mod m20260806_054515_add_email_and_google_id_to_users;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20260806_022120_create_users_table::Migration),
            Box::new(m20260806_120000_create_students_table::Migration),
            Box::new(m20260806_054515_add_email_and_google_id_to_users::Migration),
        ]
    }
}
