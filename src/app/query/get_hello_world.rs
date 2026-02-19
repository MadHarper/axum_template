use std::io::Error;

pub trait Repo {
    fn find(&self) -> Result<String, Error>;
}

pub struct GetHelloWorldQuery<R> 
where 
    R: Repo
{  
    repo: R
}


impl<R: Repo> GetHelloWorldQuery<R> {
    pub fn new(repo: R) -> Self {
        GetHelloWorldQuery { repo }
    }

    pub fn execute(&self) -> Result<String, Error> {
        self.repo.find()
    }
}