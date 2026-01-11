use proc_macro::TokenStream;
use quote::quote;
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input,
    punctuated::Punctuated,
    Attribute, Expr, Generics, Ident, Result, Token, Visibility,
};

struct OpcodesDef {
    attrs: Vec<Attribute>,
    vis: Visibility,
    _enum_token: Token![enum],
    name: Ident,
    generics: Generics,
    _brace: syn::token::Brace,
    items: Vec<OpcodeItem>,
}

enum OpcodeItem {
    Block {
        category: CategoryType,
        variants: Punctuated<OpcodeVariant, Token![,]>,
    },
    Variant {
        category: CategoryType,
        variant: OpcodeVariant,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum CategoryType {
    Normal,
    Specialized,
    Instrumented,
    Pseudo,
    Standalone,
}

#[derive(Clone)]
struct OpcodeVariant {
    name: Ident,
    arg_type: Option<syn::Type>,
    _eq: Token![=],
    value: Expr,
}

impl Parse for OpcodesDef {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let vis: Visibility = input.parse()?;
        let enum_token = input.parse()?;
        let name = input.parse()?;
        let generics: Generics = input.parse()?;

        let content;
        let brace = syn::braced!(content in input);

        let mut items = Vec::new();
        while !content.is_empty() {
             items.push(content.parse()?);
            // Consume optional comma after items
            if content.peek(Token![,]) {
                 content.parse::<Token![,]>()?;
            }
        }

        Ok(OpcodesDef {
            attrs,
            vis,
            _enum_token: enum_token,
            name,
            generics,
            _brace: brace,
            items,
        })
    }
}

impl Parse for OpcodeItem {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        
        // Determine category from attributes
        let mut category = CategoryType::Normal;
        for attr in &attrs {
            if attr.path().is_ident("specialized") {
                category = CategoryType::Specialized;
            } else if attr.path().is_ident("instrumented") {
                category = CategoryType::Instrumented;
            } else if attr.path().is_ident("pseudo") {
                category = CategoryType::Pseudo;
            } else if attr.path().is_ident("standalone") {
                category = CategoryType::Standalone;
            } else if attr.path().is_ident("normal") {
                category = CategoryType::Normal;
            }
        }

        // Check for backwards compatibility keywords if no attribute found
        if attrs.is_empty() {
             let lookahead = input.lookahead1();
            if lookahead.peek(kw::specialized) {
                input.parse::<kw::specialized>()?;
                category = CategoryType::Specialized;
            } else if lookahead.peek(kw::instrumented) {
                input.parse::<kw::instrumented>()?;
                category = CategoryType::Instrumented;
            } else if lookahead.peek(kw::pseudo) {
                input.parse::<kw::pseudo>()?;
                category = CategoryType::Pseudo;
            } else if lookahead.peek(kw::standalone) {
                input.parse::<kw::standalone>()?;
                category = CategoryType::Standalone;
            }
        }

        if input.peek(syn::token::Brace) {
            // It's a block of variants
            let content;
            let _brace = syn::braced!(content in input);
            let variants = content.parse_terminated(OpcodeVariant::parse, Token![,])?;
            Ok(OpcodeItem::Block { category, variants })
        } else {
            // It's a single variant
            let variant = input.parse()?;
            Ok(OpcodeItem::Variant { category, variant })
        }
    }
}

impl Parse for OpcodeVariant {
    fn parse(input: ParseStream) -> Result<Self> {
        let name: Ident = input.parse()?;
        
        let arg_type = if input.peek(syn::token::Paren) {
            let content;
            let _paren = syn::parenthesized!(content in input);
            Some(content.parse()?)
        } else {
            None
        };

        Ok(OpcodeVariant {
            name,
            arg_type,
            _eq: input.parse()?,
            value: input.parse()?,
        })
    }
}

mod kw {
    syn::custom_keyword!(specialized);
    syn::custom_keyword!(instrumented);
    syn::custom_keyword!(pseudo);
    syn::custom_keyword!(standalone);
}

#[proc_macro]
pub fn opcodes(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as OpcodesDef);

    let enum_name = &input.name;
    let enum_vis = &input.vis;
    let enum_attrs = &input.attrs;
    let generics = &input.generics;
    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();

    let mut normal_variants = Vec::new();
    let mut specialized_variants = Vec::new();
    let mut instrumented_variants = Vec::new();
    let mut pseudo_variants = Vec::new();
    let mut all_variants = Vec::new();

    // Collect all variants and categorize them
    for item in &input.items {
        match item {
            OpcodeItem::Block { category, variants } => {
                for variant in variants {
                    let name = &variant.name;
                    let value = &variant.value;
                    let arg_type = &variant.arg_type;
                    
                    all_variants.push((name.clone(), value.clone(), arg_type.clone()));

                    match category {
                        CategoryType::Normal => normal_variants.push((name.clone(), value.clone(), arg_type.clone())),
                        CategoryType::Specialized => specialized_variants.push((name.clone(), value.clone(), arg_type.clone())),
                        CategoryType::Instrumented => instrumented_variants.push((name.clone(), value.clone(), arg_type.clone())),
                        CategoryType::Pseudo => pseudo_variants.push((name.clone(), value.clone(), arg_type.clone())),
                        CategoryType::Standalone => {},
                    }
                }
            }
            OpcodeItem::Variant { category, variant } => {
                let name = &variant.name;
                let value = &variant.value;
                let arg_type = &variant.arg_type;
                
                all_variants.push((name.clone(), value.clone(), arg_type.clone()));

                match category {
                    CategoryType::Normal => normal_variants.push((name.clone(), value.clone(), arg_type.clone())),
                    CategoryType::Specialized => specialized_variants.push((name.clone(), value.clone(), arg_type.clone())),
                    CategoryType::Instrumented => instrumented_variants.push((name.clone(), value.clone(), arg_type.clone())),
                    CategoryType::Pseudo => pseudo_variants.push((name.clone(), value.clone(), arg_type.clone())),
                    CategoryType::Standalone => {},
                }
            }
        }
    }

    // -----------------------------------------------------------------------
    // 1. Generate OpcodeType (Simple Enum)
    // -----------------------------------------------------------------------
    let tag_name = Ident::new(&format!("{}Type", enum_name), enum_name.span());
    
    let tag_variants: Vec<_> = all_variants
        .iter()
        .map(|(name, discriminant, _)| {
            quote! { #name = #discriminant }
        })
        .collect();

    let tag_enum = quote! {
        #[repr(u32)]
        #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #enum_vis enum #tag_name {
            #(#tag_variants),*
        }
    };

    // -----------------------------------------------------------------------
    // 2. Generate Opcode (Rich Enum)
    // -----------------------------------------------------------------------
    let rich_variants: Vec<_> = all_variants
        .iter()
        .map(|(name, _, arg_type)| {
            if let Some(ty) = arg_type {
                quote! { #name(#ty) }
            } else {
                quote! { #name }
            }
        })
        .collect();

    let rich_enum = quote! {
        #(#enum_attrs)*
        #[derive(Clone, PartialEq)]
        #enum_vis enum #enum_name #ty_generics #where_clause {
            #(#rich_variants),*
        }
    };

    // -----------------------------------------------------------------------
    // 3. Conversions & Helpers
    // -----------------------------------------------------------------------

    let debug_arms: Vec<_> = all_variants
        .iter()
        .map(|(name, discriminant, arg_type)| {
             if arg_type.is_some() {
                 quote! { 
                     #enum_name::#name(arg) => {
                         write!(f, "{}({}, {:?})", stringify!(#name), #discriminant, arg)
                     }
                 }
             } else {
                 quote! {
                     #enum_name::#name => {
                         write!(f, "{}({})", stringify!(#name), #discriminant)
                     }
                 }
             }
        })
        .collect();

    let impl_debug = quote! {
        impl #impl_generics ::std::fmt::Debug for #enum_name #ty_generics #where_clause {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                match self {
                    #(#debug_arms),*
                }
            }
        }
    };
    
    // Tag -> u32 (via implicit discriminant) and u32 -> Tag (TryFrom)
    
    let tag_from_arms: Vec<_> = all_variants
        .iter()
        .map(|(name, discriminant, _)| {
            quote! { #discriminant => #tag_name::#name }
        })
        .collect();
    
    let impl_tag_conversions = quote! {
        impl From<#tag_name> for u32 {
            fn from(tag: #tag_name) -> u32 {
                tag as u32
            }
        }

        impl From<u32> for #tag_name {
            fn from(value: u32) -> Self {
                match value {
                    #(#tag_from_arms,)*
                    _ => panic!("Invalid opcode value: {}", value),
                }
            }
        }
    };

    // Opcode -> OpcodeTag
    let opcode_to_tag_arms: Vec<_> = all_variants
        .iter()
        .map(|(name, _, arg_type)| {
            if arg_type.is_some() {
                quote! { #enum_name::#name(..) => #tag_name::#name }
            } else {
                quote! { #enum_name::#name => #tag_name::#name }
            }
        })
        .collect();

    // Helper methods on OpcodeTag
    // Generate is_normal check
    let normal_arms: Vec<_> = normal_variants
        .iter()
        .map(|(name, _, _)| {
            quote! { #tag_name::#name => true }
        })
        .collect();

    // Generate is_specialized check
    let specialized_arms: Vec<_> = specialized_variants
        .iter()
        .map(|(name, _, _)| {
            quote! { #tag_name::#name => true }
        })
        .collect();

    // Generate is_instrumented check
    let instrumented_arms: Vec<_> = instrumented_variants
        .iter()
        .map(|(name, _, _)| {
            quote! { #tag_name::#name => true }
        })
        .collect();

    // Generate is_pseudo check
    let pseudo_arms: Vec<_> = pseudo_variants
        .iter()
        .map(|(name, _, _)| {
            quote! { #tag_name::#name => true }
        })
        .collect();
    
    // Generate has_argument check for Tag
    let has_arg_arms: Vec<_> = all_variants
        .iter()
        .filter_map(|(name, discriminant, _)| {
            if let Expr::Lit(expr_lit) = discriminant {
                if let syn::Lit::Int(lit_int) = &expr_lit.lit {
                    if let Ok(value) = lit_int.base10_parse::<u32>() {
                        if value >= 44 && value != 128 {
                            return Some(quote! { #tag_name::#name => true });
                        }
                    }
                }
            }
            None
        })
        .collect();

    let impl_tag_methods = quote! {
        impl #tag_name {
             pub fn is_normal(&self) -> bool {
                match self {
                    #(#normal_arms,)*
                    _ => false,
                }
            }

            pub fn is_specialized(&self) -> bool {
                match self {
                    #(#specialized_arms,)*
                    _ => false,
                }
            }

            pub fn is_instrumented(&self) -> bool {
                match self {
                    #(#instrumented_arms,)*
                    _ => false,
                }
            }

            pub fn is_pseudo(&self) -> bool {
                match self {
                    #(#pseudo_arms,)*
                    _ => false,
                }
            }

            pub fn has_argument(&self) -> bool {
                match self {
                    #(#has_arg_arms,)*
                    _ => false,
                }
            }
        }
    };
    
    let parse_arms: Vec<_> = all_variants
        .iter()
        .map(|(name, _, arg_type)| {
            if let Some(ty) = arg_type {
                quote! {
                    #tag_name::#name => {
                        let arg: #ty = ctx.into();
                        #enum_name::#name(arg)
                    }
                }
            } else {
                quote! {
                    #tag_name::#name => {
                        if ctx.arg.is_some() {
                             panic!("Unexpected argument for {}", stringify!(#name));
                        }
                        #enum_name::#name
                    }
                }
            }
        })
        .collect();

    let build_arms: Vec<_> = all_variants
        .iter()
        .map(|(name, _, arg_type)| {
            if let Some(ty) = arg_type {
                 let is_u32 = quote!(#ty).to_string() == "u32";
                 if is_u32 {
                    quote! {
                        #tag_name::#name => {
                            if let Some(arg) = arg {
                                Ok(#enum_name::#name(arg))
                            } else {
                                Err(format!("Missing argument for {}", stringify!(#name)))
                            }
                        }
                    }
                 } else {
                    quote! {
                        #tag_name::#name => {
                             Err(format!("Construction from u32 not supported for {}; use parse()", stringify!(#name)))
                        }
                    }
                 }
            } else {
                quote! {
                    #tag_name::#name => {
                        if arg.is_some() {
                             Err(format!("Unexpected argument for {}", stringify!(#name)))
                        } else {
                             Ok(#enum_name::#name)
                        }
                     }
                }
            }
        })
        .collect();

    // Determine lifetime for parse method context
    let mut ctx_lifetime = quote! { '_ };
    if let Some(lifetime) = generics.lifetimes().next() {
        let lifetime_def = &lifetime.lifetime;
        ctx_lifetime = quote! { #lifetime_def };
    }

    // Helper methods on Opcode (proxy to Tag)
    // Helper methods on Opcode (proxy to Type)
    let impl_opcode_methods = quote! {
        impl #impl_generics #enum_name #ty_generics #where_clause {
             pub fn get_type(&self) -> #tag_name {
                match self {
                     #(#opcode_to_tag_arms),*
                }
             }

             pub fn is_normal(&self) -> bool {
                self.get_type().is_normal()
             }

            pub fn is_specialized(&self) -> bool {
                self.get_type().is_specialized()
             }

            pub fn is_instrumented(&self) -> bool {
                self.get_type().is_instrumented()
            }

            pub fn is_pseudo(&self) -> bool {
                self.get_type().is_pseudo()
            }

            pub fn has_argument(&self) -> bool {
                self.get_type().has_argument()
            }
            
            pub fn parse(tag: #tag_name, ctx: crate::opcode_args::ConversionContext<#ctx_lifetime>) -> Self {
                match tag {
                    #(#parse_arms),*
                }
            }

            pub fn build(tag: #tag_name, arg: Option<u32>) -> Result<Self, String> {
                match tag {
                    #(#build_arms),*
                }
            }

            pub fn new(val: u32, arg: Option<u32>) -> Result<Self, String> {
                let tag = #tag_name::try_from(val).map_err(|_| format!("Invalid opcode: {}", val))?;
                Self::build(tag, arg)
            }
        }
    };

    TokenStream::from(quote! {
        #tag_enum
        #rich_enum
        #impl_debug
        
        #impl_tag_conversions
        
        #impl_tag_methods
        #impl_opcode_methods
    })
}