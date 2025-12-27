use crate::{models::Database, routes::routes};

pub mod models;
pub mod handlers;
pub mod routes;

#[tokio::main]
async fn main() {
    let routes = routes(Database::new()).await;
    println!("Server running on http://localhost:3030");
    warp::serve(routes).run(([127, 0, 0, 1], 3030)).await;
}
