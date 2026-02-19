use crate::app::query::get_hello_world::{Repo, GetHelloWorldQuery};

pub struct Container<R>
where
    R: Repo 
{
    pub get_hello_world_query: GetHelloWorldQuery<R>
}
