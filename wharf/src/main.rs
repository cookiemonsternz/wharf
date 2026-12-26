use glam::{DQuat, DVec3, dvec3};

use crate::ecs::{
    component::{Component, ComponentStorage, StorageError},
    entity::Entity,
    world::World,
};

pub mod ecs;

fn main() {
    println!("Hello, world!");
    let world = World::default();
    let transform = Transform {
        position: dvec3(16., 10., 1.5),
        rotation: DQuat::IDENTITY,
        scale: DVec3::Y,
    };
}

// #[derive(wharf_macros::Component)]
// #[soa]
pub struct Transform {
    position: glam::DVec3,
    rotation: glam::DQuat,
    scale: glam::DVec3,
}

#[derive(Default)]
pub struct TransformStorage {
    entities: Vec<Entity>, // Array of entities, indexed by field index
    sparse: Vec<usize>,    // Array of field indexes, indexed by entity id (effectively a hashmap)
    position: Vec<glam::DVec3>,
    rotation: Vec<glam::DQuat>,
    scale: Vec<glam::DVec3>,
}

pub struct TransformView<'a> {
    position: &'a glam::DVec3,
    rotation: &'a glam::DQuat,
    scale: &'a glam::DVec3,
}

pub struct TransformViewMut<'a> {
    position: &'a mut glam::DVec3,
    rotation: &'a mut glam::DQuat,
    scale: &'a mut glam::DVec3,
}

impl TransformStorage {
    #[doc = r" Index is internally stored with 0 representing invalid, all valid start from 1, shifted down for access"]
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

impl ComponentStorage<Transform> for TransformStorage {
    fn insert(&mut self, entity: Entity, component: Transform) -> Result<(), StorageError> {
        if self.contains(entity)? {
            return Err(StorageError::ComponentAlreadyExists);
        };

        self.position.push(component.position);
        self.rotation.push(component.rotation);
        self.scale.push(component.scale);

        let index = self.position.len() - 1;

        if entity.id.get_index() >= self.sparse.len() {
            self.sparse.resize(entity.id.get_index(), 0);
        }

        self.sparse[entity.id.get_index()] = index + 1;
        self.entities.push(entity);

        Ok(())
    }

    fn remove(&mut self, entity: Entity) -> Result<Transform, StorageError> {
        let index = self.get_index(entity)?;

        let last_item_index = self.position.len() - 1;

        let position = self.position.swap_remove(index);
        let rotation = self.rotation.swap_remove(index);
        let scale = self.scale.swap_remove(index);

        if index != last_item_index {
            let last_item_entity = match self.get_entity(last_item_index) {
                Some(entity) => entity,
                None => return Err(StorageError::ComponentNotFound),
            };

            self.sparse[last_item_entity.id.get_index()] = index + 1;
            self.entities[index] = last_item_entity;
        }

        self.sparse[entity.id.get_index()] = 0;

        Ok(Transform {
            position,
            rotation,
            scale,
        })
    }

    fn contains(&self, entity: Entity) -> Result<bool, StorageError> {
        match self.get_index(entity) {
            Ok(_) => Ok(true),
            Err(StorageError::ComponentNotFound) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn get(&self, entity: Entity) -> Result<TransformView<'_>, StorageError> {
        let index = self.get_index(entity)?;

        Ok(TransformView {
            position: &self.position[index],
            rotation: &self.rotation[index],
            scale: &self.scale[index],
        })
    }

    fn get_mut(&mut self, entity: Entity) -> Result<TransformViewMut<'_>, StorageError> {
        let index = self.get_index(entity)?;

        Ok(TransformViewMut {
            position: &mut self.position[index],
            rotation: &mut self.rotation[index],
            scale: &mut self.scale[index],
        })
    }
}

impl Component for Transform {
    type Storage = TransformStorage;
    type View<'a> = TransformView<'a>;
    type ViewMut<'a> = TransformViewMut<'a>;
}
