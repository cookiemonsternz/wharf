use std::{
    any::{Any, TypeId, type_name, type_name_of_val},
    collections::HashMap,
};

use crate::ecs::{
    component::{Component, ComponentStorage, ErasedStorage, StorageError},
    entity::Entity,
};

use gen_id::{GenIndexError, GenIndexSet};

// Errors
#[derive(Debug, Clone)]
pub enum ComponentError {
    AlreadyExists,
    NotFound,
    StaleReference,
}

impl From<StorageError> for ComponentError {
    fn from(value: StorageError) -> Self {
        match value {
            StorageError::ComponentNotFound => ComponentError::NotFound,
            StorageError::StaleEntity => ComponentError::StaleReference,
            StorageError::StorageCorrupted => panic!("Storage corrupted"),
            StorageError::ComponentAlreadyExists => ComponentError::AlreadyExists,
        }
    }
}

#[derive(Debug, Clone)]
pub enum EntityError {
    AlreadyDeleted,
}

impl From<GenIndexError> for EntityError {
    fn from(value: GenIndexError) -> Self {
        match value {
            GenIndexError::AlreadyDeleted => EntityError::AlreadyDeleted,
        }
    }
}

#[derive(Default)]
pub struct World {
    storages: HashMap<TypeId, Box<dyn ErasedStorage>>,
    idx_set: GenIndexSet<usize, usize>,
}

// Internals
impl World {
    fn storage<T: Component>(&self) -> Option<&T::Storage> {
        self.storages
            .get(&TypeId::of::<T>())
            .and_then(|storage| storage.as_ref().as_any().downcast_ref::<T::Storage>())
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut T::Storage> {
        self.storages
            .get_mut(&TypeId::of::<T>())
            .and_then(|storage| storage.as_mut().as_any_mut().downcast_mut::<T::Storage>())
    }

    fn create_storage<T: Component>(&mut self) {
        self.storages
            .insert(TypeId::of::<T>(), Box::new(T::Storage::default()));
    }

    // Bad bad no good, do more efficiently later pls
    fn get_or_create_storage<T: Component>(&mut self) -> &T::Storage {
        if self.storage::<T>().is_some() {
            return self.storage::<T>().unwrap();
        } else {
            self.create_storage::<T>();
            return self.storage::<T>().expect("Could not create storage");
        }
    }

    fn get_or_create_storage_mut<T: Component>(&mut self) -> &mut T::Storage {
        if self.storage::<T>().is_some() {
            return self.storage_mut::<T>().unwrap();
        } else {
            self.create_storage::<T>();

            return self.storage_mut::<T>().expect("Could not create storage");
        }
    }
}

// Public API
impl World {
    pub fn create_entity(&mut self) -> Entity {
        let idx = self.idx_set.next();
        Entity { id: idx }
    }

    pub fn free_entity(&mut self, entity: Entity) -> Result<(), EntityError> {
        self.idx_set
            .delete_index(entity.id)
            .map_err(|err| err.into())
    }

    pub fn get_component<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::View<'_>, ComponentError> {
        let storage = self.get_or_create_storage::<T>();
        storage.get(entity).map_err(|err| err.into())
    }

    pub fn get_component_mut<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::ViewMut<'_>, ComponentError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.get_mut(entity).map_err(|err| err.into())
    }

    pub fn add_component<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), ComponentError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.insert(entity, component).map_err(|err| err.into())
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Result<T, ComponentError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.remove(entity).map_err(|err| err.into())
    }

    pub fn has_component<T: Component>(&mut self, entity: Entity) -> Result<bool, ComponentError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.contains(entity).map_err(|err| err.into())
    }
}
