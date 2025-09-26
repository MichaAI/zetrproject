use std::{str::FromStr, sync::OnceLock};

use proc_macro::TokenStream;
use quote::quote;
use syn::{self, LitStr, parse_macro_input};
use tokenizers::Tokenizer;

static TOKENIZER: OnceLock<Tokenizer> = OnceLock::new();

fn get_tokenizer() -> &'static Tokenizer {
    TOKENIZER.get_or_init(|| {
        Tokenizer::from_str(include_str!("../tokenizer.json")).expect("Cant find tokenizer")
    })
}

#[proc_macro]
pub fn tokenize(stream: TokenStream) -> TokenStream {
    let lit = parse_macro_input!(stream as LitStr);
    let text = lit.value();

    let binding = get_tokenizer().encode(text, false).unwrap();
    let tokens = binding.get_tokens();

    let token_lits: Vec<proc_macro2::TokenStream> = tokens
        .into_iter()
        .map(|t| t.replace("▁", " "))
        .map(|t| {
            let escaped = syn::LitStr::new(&t, proc_macro2::Span::call_site());
            quote! { #escaped }
        })
        .collect();

    let expanded = quote! {
        &[
            #(#token_lits),*
        ]
    };

    TokenStream::from(expanded)
}
