use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::{FnArg, ReturnType};

pub fn shader(_attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let item = syn::parse2::<syn::ItemFn>(item)?;
    let name = &item.sig.ident;
    let name_shader = format_ident!("{}_shader", name.to_string());
    let name_shader_fn = format_ident!("{}_shader_fn", name.to_string());

    let unit = syn::Type::Tuple(syn::TypeTuple {
        attrs: Vec::new(),
        paren_token: syn::token::Paren::default(),
        elems: Punctuated::new(),
    });
    let arg = item
        .sig
        .inputs
        .iter()
        .map(|arg| match arg {
            FnArg::Receiver(_) => panic!("self receiver on freestanding function"),
            FnArg::Typed(arg) => &*arg.ty,
        })
        .collect::<Vec<_>>();
    let ret = match &item.sig.output {
        ReturnType::Default => &unit,
        ReturnType::Type(_, ty) => &*ty,
    };
    let trait_shader = quote!(crate::infra::Shader);

    Ok(quote! {
        #item

        #[allow(non_camel_case_types)]
        #[derive(Copy, Clone, Default)]
        pub struct #name_shader;

        impl #trait_shader for #name_shader {
            const NAME: &str = ::core::stringify!(#name_shader_fn);
            type Arg = (#(#arg),*);
            type Ret = #ret;
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn #name_shader_fn() {
            // type Arg = (#arg);
            // <Arg as ToU32Array>::LEN;
            // <Arg as ToU32Array>::read();
            let ret = i32_add(a, b);
        }
    })
}
