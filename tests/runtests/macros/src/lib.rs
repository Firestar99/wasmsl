mod shader;

#[proc_macro_attribute]
pub fn shader(
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    shader::shader(attr.into(), item.into())
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
