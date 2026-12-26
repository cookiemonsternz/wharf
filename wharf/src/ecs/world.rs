use std::{any::TypeId, collections::HashMap};

use crate::ecs::{
    component::{Component, ComponentStorage, ErasedStorage, StorageError},
    entity::Entity,
};

use gen_id::{GenIndexError, GenIndexSet};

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
            .and_then(|storage| storage.as_any().downcast_ref::<T::Storage>())
    }

    fn storage_mut<T: Component>(&mut self) -> Option<&mut T::Storage> {
        self.storages
            .get_mut(&TypeId::of::<T>())
            .and_then(|storage| storage.as_any_mut().downcast_mut::<T::Storage>())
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

    pub fn free_entity(&mut self, entity: Entity) -> Result<(), GenIndexError> {
        self.idx_set.delete_index(entity.id)
    }

    pub fn get_component<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::View<'_>, StorageError> {
        let storage = self.get_or_create_storage::<T>();
        storage.get(entity)
    }

    pub fn get_component_mut<T: Component>(
        &mut self,
        entity: Entity,
    ) -> Result<T::ViewMut<'_>, StorageError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.get_mut(entity)
    }

    pub fn add_component<T: Component>(
        &mut self,
        entity: Entity,
        component: T,
    ) -> Result<(), StorageError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.insert(entity, component)
    }

    pub fn remove_component<T: Component>(&mut self, entity: Entity) -> Result<T, StorageError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.remove(entity)
    }

    pub fn has_component<T: Component>(&mut self, entity: Entity) -> Result<bool, StorageError> {
        let storage = self.get_or_create_storage_mut::<T>();
        storage.contains(entity)
    }
}
