mod app;
mod di;

use axum::{Router, routing::get, extract::State};
use tokio::net::TcpListener;
use app::query::get_hello_world::{GetHelloWorldQuery, Repo};
use app::repo::repository::Repository;
use di::container::Container;
use std::sync::Arc;

use crate::di::container;

#[tokio::main]
async fn main() {
    let repo = Repository::new();
    let query = GetHelloWorldQuery::new(repo);
    let container = Container{get_hello_world_query: query};

    let app = get_router(Arc::new(container));
    // http://localhost:3000/hello
    let listener =  TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn handler<R>(State(container): State<Arc<Container<R>>>) -> String
where 
    R: Repo + Send + Sync + 'static
{
    let result = container.get_hello_world_query.execute();
    result.unwrap()
    
}

fn get_router<R>(container: Arc<Container<R>>) -> Router 
where
    R: Repo + Send + Sync + 'static
{
    Router::new().route("/hello", get(handler)).with_state(container)
}