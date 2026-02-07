#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Inquire(#[from] inquire::error::InquireError),
    #[error(transparent)]
    StdIO(#[from] std::io::Error),
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
