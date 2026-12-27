use core::num;

use proc_macro::TokenStream;
use quote::{format_ident, quote};
use syn::{Attribute, DeriveInput, Ident};

enum StorageType {
    SOA,
    AOS,
}

fn get_struct_storage_type(attrs: &[Attribute]) -> Result<StorageType, String> {
    let mut storage_type = None;

    for attr in attrs {
        let current_type = match attr.meta {
            syn::Meta::Path(ref path) => match path.get_ident().map(|i| i.to_string()).as_deref() {
                Some("soa") => Some(StorageType::SOA),
                Some("aos") => Some(StorageType::AOS),
                _ => None,
            },
            _ => None,
        };

        if let Some(current_type) = current_type {
            if storage_type.is_some() {
                return Err(
                    "More than one storage specifier given. Only use either #[soa] or #[aos]"
                        .to_string(),
                );
            }

            storage_type = Some(current_type);
        }
    }

    storage_type.ok_or_else(|| "No storage specifier given. Add #[soa] or #[aos]".to_string())
}

#[proc_macro_derive(Component, attributes(aos, soa))]
pub fn derive_component(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as DeriveInput);

    let struct_ident = input.ident;
    let struct_generated_mod_ident =
        format_ident!("{}_generated", &&struct_ident.to_string().to_lowercase());
    let storage_struct_ident = format_ident!("{}Storage", struct_ident);
    let view_struct_ident = format_ident!("{}View", struct_ident);
    let view_struct_mut_ident = format_ident!("{}ViewMut", struct_ident);

    // Get struct storage type
    let storage_type = match get_struct_storage_type(&input.attrs) {
        Ok(storage_type) => storage_type,
        Err(err) => {
            return syn::Error::new_spanned(struct_ident, err)
                .to_compile_error()
                .into();
        }
    };

    // Get struct data
    let data_struct = match input.data {
        syn::Data::Struct(data_struct) => data_struct,
        syn::Data::Enum(_) => panic!("Cannot create Component from Enum"),
        syn::Data::Union(_) => panic!("Cannot create Component from Union"),
    };
    let fields = match data_struct.fields {
        syn::Fields::Named(fields_named) => fields_named.named,
        syn::Fields::Unnamed(_) => panic!("Cannot create Component from Tuple Struct"),
        syn::Fields::Unit => panic!("Cannot create Component from Unit Struct"),
    };

    // Array of field names
    let field_idents: Vec<_> = fields
        .iter()
        .map(|x| {
            x.ident
                .clone()
                .expect("Cannot create Component with field from Tuple Struct")
        })
        .collect();
    let first_field_ident = field_idents[0].clone();

    // Array of field types
    let field_types: Vec<_> = fields.iter().map(|x| x.ty.clone()).collect();

    let getter_idents: Vec<_> = field_idents
        .iter()
        .map(|x| format_ident!("get_{}", x))
        .collect();
    let getter_mut_idents: Vec<_> = field_idents
        .iter()
        .map(|x| format_ident!("get_{}_mut", x))
        .collect();
    let setter_idents: Vec<_> = field_idents
        .iter()
        .map(|x| format_ident!("set_{}", x))
        .collect();

    let out = match storage_type {
        StorageType::SOA => quote! {
            pub use #struct_generated_mod_ident::*;
            mod #struct_generated_mod_ident {
                use crate::ecs::entity::Entity;
                use crate::ecs::component::StorageError;
                use crate::ecs::component::ErasedStorage;
                use crate::ecs::component::ComponentStorage;
                use std::any::Any;
                use std::result::Result;
                use super::#struct_ident;

                #[derive(Default, Debug)]
                pub struct #storage_struct_ident {
                    entities: Vec<Entity>,
                    sparse: Vec<usize>,
                    #(#field_idents: Vec<#field_types>),*
                }

                impl ErasedStorage for #storage_struct_ident {
                    fn as_any(&self) -> &dyn Any {
                        self
                    }

                    fn as_any_mut(&mut self) -> &mut dyn Any {
                        self
                    }

                    // Todo: Pass Result<T, StorageError> instead
                    fn remove_entity(&mut self, entity: Entity) -> Result<(), StorageError> {
                        self.remove(entity).map(|_| ())
                    }
                }

                #[derive(Debug)]
                pub struct #view_struct_ident<'a> {
                    #(pub #field_idents: &'a #field_types),*
                }

                #[derive(Debug)]
                pub struct #view_struct_mut_ident<'a> {
                    #(pub #field_idents: &'a mut #field_types),*
                }

                impl<'a> #view_struct_ident<'a> {
                    #(pub fn #getter_idents(&self) -> &'a #field_types {
                        self.#field_idents
                    })*
                }

                impl<'a> #view_struct_mut_ident<'a> {
                    #(pub fn #getter_idents(&self) -> &#field_types {
                        self.#field_idents
                    })*

                    #(pub fn #getter_mut_idents(&mut self) -> &mut #field_types {
                        self.#field_idents
                    })*

                    #(pub fn #setter_idents(&mut self, new: #field_types) {
                        *self.#field_idents = new;
                    })*
                }

                impl #storage_struct_ident {
                    /// Index is internally stored with 0 representing invalid, all valid start from 1, shifted down for access
                    fn get_index(&self, entity: Entity) -> Result<usize, StorageError> {
                        let index = *self
                            .sparse
                            .get(entity.id.get_index())
                            .ok_or(StorageError::ComponentNotFound)?;

                        if index == 0 {
                            return Err(StorageError::ComponentNotFound);
                        }

                        // Actual index
                        let index = index - 1;

                        let stored_id = self
                            .entities
                            .get(index)
                            .ok_or(StorageError::StorageCorrupted)?
                            .id;

                        if stored_id != entity.id {
                            return Err(StorageError::StaleEntity);
                        }

                        Ok(index)
                    }

                    fn get_entity(&self, index: usize) -> Option<Entity> {
                        self.entities.get(index).copied()
                    }
                }

                impl ComponentStorage<#struct_ident> for #storage_struct_ident {
                    fn insert(&mut self, entity: Entity, component: #struct_ident) -> Result<(), StorageError> {
                        if self.contains(entity)? {
                            return Err(StorageError::ComponentAlreadyExists);
                        }

                        #(self.#field_idents.push(component.#field_idents);)*

                        let index = self.#first_field_ident.len() - 1;

                        if entity.id.get_index() >= self.sparse.len() {
                            self.sparse.resize(entity.id.get_index() + 1, 0);
                        }

                        self.sparse[entity.id.get_index()] = index + 1;
                        self.entities.push(entity);

                        Ok(())
                    }

                    fn remove(&mut self, entity: Entity) -> Result<#struct_ident, StorageError> {
                        let index = self.get_index(entity)?;

                        let last_item_index = self.#first_field_ident.len() - 1;

                        // Remove fields from storage
                        #(let #field_idents = self.#field_idents.swap_remove(index);)*

                        if index != last_item_index {
                            let last_item_entity = match self.get_entity(last_item_index) {
                                Some(entity) => entity,
                                None => return Err(StorageError::ComponentNotFound),
                            };

                            // Update last item to current index and vice versa
                            self.sparse[last_item_entity.id.get_index()] = index + 1;
                            self.entities[index] = last_item_entity;
                        } else {
                            self.entities.remove(index);
                        }

                        // Make old entity invalid
                        self.sparse[entity.id.get_index()] = 0;

                        Ok(#struct_ident {
                            #(#field_idents),*
                        })
                    }

                    fn contains(&self, entity: Entity) -> Result<bool, StorageError> {
                        match self.get_index(entity) {
                            Ok(_) => Ok(true),
                            Err(StorageError::ComponentNotFound) => Ok(false),
                            Err(e) => Err(e),
                        }
                    }

                    fn get(&self, entity: Entity) -> Result<#view_struct_ident<'_>, StorageError> {
                        let index = self.get_index(entity)?;

                        Ok(#view_struct_ident {
                            #(#field_idents: &self.#field_idents[index]),*
                        })
                    }

                    fn get_mut(&mut self, entity: Entity) -> Result<#view_struct_mut_ident<'_>, StorageError> {
                        let index = self.get_index(entity)?;

                        Ok(#view_struct_mut_ident {
                            #(#field_idents: &mut self.#field_idents[index]),*
                        })
                    }
                }

                impl crate::ecs::component::Component for #struct_ident {
                    type Storage = #storage_struct_ident;
                    type View<'a> = #view_struct_ident<'a>;
                    type ViewMut<'a> = #view_struct_mut_ident<'a>;
                }
            }

        }
        .into(),
        StorageType::AOS => todo!()
    };

    println!("{}", out);

    out
}
