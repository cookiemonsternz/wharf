use std::{any::Any, fmt::Debug};

use super::entity::Entity;

pub trait Component: 'static
where
    Self: Sized,
{
    type Storage: ComponentStorage<Self> + ErasedStorage + Default;

    type View<'a>
    where
        Self: 'a;

    type ViewMut<'a>
    where
        Self: 'a;
}

// For Component Storage structs, macro defines the impls per type
pub trait ComponentStorage<T: Component>: Any + Debug {
    /// Insert this component into storage attached to the given entity
    fn insert(&mut self, entity: Entity, component: T) -> Result<(), StorageError>;
    /// Remove this component from storage attached to the given entity
    fn remove(&mut self, entity: Entity) -> Result<T, StorageError>;
    /// Check if the storage contains this component for the given entity
    fn contains(&self, entity: Entity) -> Result<bool, StorageError>;

    /// Get this component attached to the given entity
    fn get(&self, entity: Entity) -> Result<T::View<'_>, StorageError>;
    /// Get this component attached to the given entity, mutable
    fn get_mut(&mut self, entity: Entity) -> Result<T::ViewMut<'_>, StorageError>;
}

pub trait ErasedStorage: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn remove_entity(&mut self, entity: Entity) -> Result<(), StorageError>;
}

pub trait ErasedComponentView: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Any> ErasedComponentView for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[derive(Debug)]
pub enum StorageError {
    ComponentNotFound,
    StaleEntity,
    StorageCorrupted,
    ComponentAlreadyExists,
}
