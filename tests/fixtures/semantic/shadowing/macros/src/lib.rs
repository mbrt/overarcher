use proc_macro::TokenStream;

#[proc_macro]
pub fn selected(_: TokenStream) -> TokenStream {
    "crate::one()".parse().unwrap()
}

#[proc_macro_derive(BeforeShadow)]
pub fn before(_: TokenStream) -> TokenStream {
    "pub const fn generated_before() -> u8 { selected!() }"
        .parse()
        .unwrap()
}

#[proc_macro_derive(AfterShadow)]
pub fn after(_: TokenStream) -> TokenStream {
    "macro_rules! selected { () => { crate::two() } }
     pub const fn generated_after() -> u8 { selected!() }"
        .parse()
        .unwrap()
}
