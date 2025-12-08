/*
    Created using RustRover
    Author: Abhijeet Ashok Muneshwar
    Date:   08-12-2025
    Time:   08:39 pm
*/

#[cfg(test)]
mod tests {
    use serde_json::json;
    use sqlx::{Executor, PgPool};
    use std::env;
    use uuid::Uuid;

    #[tokio::test]
    async fn repo_create_get_delete_flow() {
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let pool = PgPool::connect(&database_url).await.unwrap();

        // ensure migrations ran or run here
        sqlx::query!("TRUNCATE TABLE todos").execute(&pool).await.unwrap();

        // create via repo directly...
        // You can reuse repo::TodoRepo as in code to test create/get/update/delete.
    }
}
