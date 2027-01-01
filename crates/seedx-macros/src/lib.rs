//! Optional procedural macros for Seedx.
//!
//! Macros are never required in Seedx; plain Rust structs, traits, and builders
//! remain the primary API.

use proc_macro::TokenStream;

/// Optional attribute macro marking a Seedx entrypoint function.
#[proc_macro_attribute]
pub fn main(_attr: TokenStream, item: TokenStream) -> TokenStream {
    item
}
