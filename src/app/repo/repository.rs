use std::io::Error;
use crate::app::query::get_hello_world::Repo;

pub struct Repository;

impl Repository {
    pub fn new() -> Self {
        Repository
    }
}

impl Repo for Repository {
    fn find(&self) -> Result<String, Error> {
        Ok("Hello Alex and the best basketballer Alexa!".to_string())
    }
}