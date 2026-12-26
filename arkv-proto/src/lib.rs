mod includes {
    include!(concat!(env!("OUT_DIR"), "/index.rs"));
}

pub use includes::arkv::*;
