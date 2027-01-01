mod includes {
    include!(concat!(env!("OUT_DIR"), "/index.rs"));
}

pub use includes::arkv::*;

pub mod metadata {
    pub const REDIRECT_MSG: &str = "arkv.Redirect";
    pub const REDIRECT_ADDR: &str = "arkv.leader-addr";
}
