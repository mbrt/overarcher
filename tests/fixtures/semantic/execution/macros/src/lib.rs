use proc_macro::{TokenStream, TokenTree};
use std::{fs, path::Path};

#[proc_macro]
pub fn make_record(input: TokenStream) -> TokenStream {
    let Some(TokenTree::Literal(marker)) = input.into_iter().next() else {
        panic!("expected a marker path string");
    };
    let marker = marker.to_string();
    let marker = marker.trim_matches('"');
    if Path::new(marker).is_absolute() {
        fs::write(marker, "proc macro ran\n").unwrap();
    }
    "pub struct MacroGenerated;
     impl MacroGenerated {
         pub fn generated_value(&self) -> usize { 41 }
     }"
    .parse()
    .unwrap()
}
