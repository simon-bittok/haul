pub(crate) mod app;
pub(crate) mod error;

pub use self::{
    app::App,
    error::{Error, Result},
};
