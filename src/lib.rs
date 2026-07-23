#![allow(non_camel_case_types)]
#![allow(non_upper_case_globals)]
#![allow(non_snake_case)]
#![allow(dead_code)]

mod bindings {
    #[cfg(docsrs)]
    include!("bindings.rs");
    #[cfg(not(docsrs))]
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
    
}

pub use bindings::*;
pub const MINIEXIV_OK: i32 = 0;
pub const MINIEXIV_ERROR: i32 = -1;
pub const MINIEXIV_ITERATOR_END: i32 = 0;
pub const MINIEXIV_ITERATOR_HAS_NEXT:i32 = 1;