use std::{
    any::{Any, TypeId, type_name, type_name_of_val},
    collections::HashMap,
    ops::Index,
};

use crate::ecs::{
    component::{Component, ComponentStorage, ErasedStorage, StorageError},
    entity::Entity,
};

use gen_id::{GenIndexError, GenIndexSet};

// Errors
#[derive(Debug, Clone)]
pub enum WorldError {
    ComponentAlreadyExists,
    ComponentNotFound,
    ComponentStaleReference,
    EntityAlreadyDeleted,
}

impl From<StorageError> for WorldError {
    fn from(value: StorageError) -> Self {
        match value {
            StorageError::ComponentNotFound => WorldError::ComponentNotFound,
            StorageError::StaleEntity => WorldError::ComponentStaleReference,
            StorageError::StorageCorrupted => panic!("Storage corrupted"),
            StorageError::ComponentAlreadyExists => WorldError::ComponentAlreadyExists,
        }
    }
}

impl From<GenIndexError> for WorldError {
    fn from(value: GenIndexError) -> Self {
        match value {
            GenIndexError::AlreadyDeleted => WorldError::EntityAlreadyDeleted,
        }
    }
}

#[derive(Default)]
pub struct World {
    storages: HashMap<TypeId, Box<dyn ErasedStorage>>,
    entity_components: HashMap<Entity, Vec<TypeId>>,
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
        let entity = Entity { id: idx };

        self.entity_components.insert(entity, Vec::new());

        entity
    }

    pub fn free_entity(&mut self, entity: Entity) -> Result<(), WorldError> {
        let components = match self.entity_components.get(&entity) {
            Some(components) => components,
            None => panic!("Bad world state! Entity incorrectly created!"),
        };

        for component_type in components {
            let storage = self
                .storages
                .get_mut(component_type)
                .expect("Storage not created yet! How!!!");

            storage.remove_entity(entity)?;
        }

        self.idx_set
            .delete_index(entity.id)
            .map_err(|err| err.into())
    }

    pub fn get_component<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::View<'_>, WorldError> {
        let storage = self.get_or_create_storage::<T>();
        storage.get(entity).map_err(|err| err.into())
    }

    pub fn get_component_mut<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::ViewMut<'_>, WorldError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.get_mut(entity).map_err(|err| err.into())
    }

    pub fn add_component<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), WorldError> {
        let entity_components = match self.entity_components.get_mut(&entity) {
            Some(x) => x,
            None => panic!("Bad world state! Entity incorrectly created!"),
        };

        match entity_components
            .iter()
            .position(|x| x == &TypeId::of::<T>())
        {
            Some(_) => return Err(WorldError::ComponentAlreadyExists),
            None => entity_components.push(TypeId::of::<T>()),
        };

        let storage = self.get_or_create_storage_mut::<T>();
        storage.insert(entity, component).map_err(|err| err.into())
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Result<T, WorldError> {
        let entity_components = match self.entity_components.get_mut(&entity) {
            Some(x) => x,
            None => panic!("Bad world state! Entity incorrectly created!"),
        };

        match entity_components
            .iter()
            .position(|x| x == &TypeId::of::<T>())
        {
            Some(index) => entity_components.swap_remove(index),
            None => return Err(WorldError::ComponentNotFound),
        };

        let storage = self.get_or_create_storage_mut::<T>();
        storage.remove(entity).map_err(|err| err.into())
    }

    pub fn has_component<T: Component>(&mut self, entity: Entity) -> Result<bool, WorldError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.contains(entity).map_err(|err| err.into())
    }
}
