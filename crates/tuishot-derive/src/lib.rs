//! Derive macro for `tuishot::Tuishot`. See the `tuishot` crate docs for
//! usage; this file is the implementation.
//!
//! The derive only handles *identity* — what screens exist, what they're
//! called, what they describe. Visual settings (output dir, size, colors)
//! live in `tuishot.toml` at the crate root.

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Fields, LitStr, Meta, Token};

#[proc_macro_derive(Tuishot, attributes(tuishot))]
pub fn derive_tuishot(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    let enum_name = &input.ident;

    let Data::Enum(data_enum) = &input.data else {
        return syn::Error::new_spanned(&input, "Tuishot can only be derived on enums")
            .to_compile_error()
            .into();
    };

    // v0 only supports unit variants. Struct/tuple variants come later via
    // an `Examples` hook the user implements.
    let mut name_arms = Vec::new();
    let mut desc_arms = Vec::new();
    let mut all_unit_entries = Vec::new();

    for v in &data_enum.variants {
        let vident = &v.ident;

        if !matches!(v.fields, Fields::Unit) {
            return syn::Error::new_spanned(
                v,
                "tuishot v0 only supports unit variants; struct/tuple variants will be added via an Examples hook",
            )
            .to_compile_error()
            .into();
        }

        let mut name = vident.to_string().to_lowercase();
        let mut description: Option<String> = None;

        for attr in &v.attrs {
            if !attr.path().is_ident("tuishot") {
                continue;
            }
            let parsed = attr.parse_args_with(
                syn::punctuated::Punctuated::<Meta, Token![,]>::parse_terminated,
            );
            let Ok(items) = parsed else { continue };
            for item in items {
                if let Meta::NameValue(nv) = item {
                    if let syn::Expr::Lit(syn::ExprLit {
                        lit: syn::Lit::Str(s), ..
                    }) = &nv.value
                    {
                        if nv.path.is_ident("name") {
                            name = s.value();
                        } else if nv.path.is_ident("description") {
                            description = Some(s.value());
                        }
                    }
                }
            }
        }

        let name_lit = LitStr::new(&name, vident.span());
        name_arms.push(quote! { Self::#vident => #name_lit, });

        let desc_arm = match description {
            Some(d) => {
                let lit = LitStr::new(&d, vident.span());
                quote! { Self::#vident => ::core::option::Option::Some(#lit), }
            }
            None => quote! { Self::#vident => ::core::option::Option::None, },
        };
        desc_arms.push(desc_arm);

        all_unit_entries.push(quote! { Self::#vident });
    }

    let render_trait_ident = syn::Ident::new(
        &format!("{}Render", enum_name),
        enum_name.span(),
    );

    let expanded = quote! {
        impl #enum_name {
            /// Every canonical screen as a `Vec<Self>`.
            pub fn all_screens() -> ::std::vec::Vec<Self> {
                ::std::vec![ #( #all_unit_entries ),* ]
            }

            /// Capture every screen, overwriting on drift. For intentional updates.
            pub fn update_all() -> ::std::result::Result<(), ::tuishot::CaptureError> {
                ::tuishot::capture::run_all::<Self, _>(
                    ::std::env!("CARGO_MANIFEST_DIR"),
                    ::tuishot::capture::Mode::Update,
                    Self::all_screens(),
                )
            }

            /// Capture every screen, failing on drift. For `cargo test` / CI.
            /// Honors `TUISHOT_UPDATE=1` (switches to update mode so the same
            /// test target drives both flows).
            pub fn check_all() -> ::std::result::Result<(), ::tuishot::CaptureError> {
                ::tuishot::capture::run_all::<Self, _>(
                    ::std::env!("CARGO_MANIFEST_DIR"),
                    ::tuishot::capture::Mode::Check,
                    Self::all_screens(),
                )
            }
        }

        impl ::tuishot::Capture for #enum_name {
            fn render(&self, buf: &mut ::ratatui::buffer::Buffer, area: ::ratatui::layout::Rect) {
                <Self as #render_trait_ident>::render(self, buf, area)
            }
            fn name(&self) -> &'static ::core::primitive::str {
                match self { #( #name_arms )* }
            }
            fn description(&self) -> ::core::option::Option<&'static ::core::primitive::str> {
                match self { #( #desc_arms )* }
            }
        }

        /// Per-enum render trait. The derive generates a `Capture` impl that
        /// forwards to this; you implement it with your actual draw logic.
        pub trait #render_trait_ident {
            fn render(&self, buf: &mut ::ratatui::buffer::Buffer, area: ::ratatui::layout::Rect);
        }
    };

    expanded.into()
}
