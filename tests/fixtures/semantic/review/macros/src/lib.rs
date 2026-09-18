use proc_macro::TokenStream;

#[proc_macro_derive(First)]
pub fn first(_: TokenStream) -> TokenStream {
    "impl crate::First for Subject { fn ping(&self) -> u8 { crate::one() } }"
        .parse()
        .unwrap()
}

#[proc_macro_derive(Second)]
pub fn second(_: TokenStream) -> TokenStream {
    "impl crate::Second for Subject { fn ping(&self) -> u8 { crate::two() } }"
        .parse()
        .unwrap()
}
