use glam::{DQuat, DVec3, dvec3};

use crate::ecs::world::World;

pub mod ecs;

fn main() {
    let mut world = World::default();
    let transform = Transform {
        position: dvec3(16., 10., 1.5),
        rotation: DQuat::IDENTITY,
        scale: DVec3::Y,
    };

    let entity = world.create_entity();
    println!("Created entity: {:?}", entity.id);
    world
        .add_component::<Transform>(entity, transform.clone())
        .unwrap();

    let transform_view = world.get_component::<Transform>(entity);

    println!("View: {:?}", transform_view);

    let mut transform_view_mut: TransformViewMut =
        match world.get_component_mut::<Transform>(entity) {
            Ok(view) => view,
            Err(e) => {
                println!("{:?}", e);
                return;
            }
        };

    transform_view_mut.set_position(DVec3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    });
    // transform_view_mut.position.x = 1.0;
    // transform_view_mut;

    println!("ViewMut: {:?}", transform_view_mut);

    let transform_view = world.get_component::<Transform>(entity);

    println!("View after: {:?}", transform_view);

    match world.remove_component::<Transform>(entity) {
        Ok(_) => println!("Deleted component"),
        Err(e) => println!("{:?}", e),
    };

    match world.get_component::<Transform>(entity) {
        Ok(component) => println!("COMPONENT NOT REMOVED"),
        Err(e) => println!("{:?}", e),
    };

    println!("*** Adding component again to check generational ids");
    world
        .add_component::<Transform>(entity, transform.clone())
        .unwrap();

    let transform_view = world.get_component::<Transform>(entity);

    println!("View: {:?}", transform_view);

    let mut transform_view_mut: TransformViewMut =
        match world.get_component_mut::<Transform>(entity) {
            Ok(view) => view,
            Err(e) => {
                println!("{:?}", e);
                return;
            }
        };

    transform_view_mut.set_position(DVec3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    });
    // transform_view_mut.position.x = 1.0;
    // transform_view_mut;

    println!("ViewMut: {:?}", transform_view_mut);

    let transform_view = world.get_component::<Transform>(entity);

    println!("View after: {:?}", transform_view);

    println!("*** Deleting component and entity, then recreating entity to check gen ids");

    match world.remove_component::<Transform>(entity) {
        Ok(_) => println!("Deleted component"),
        Err(e) => println!("{:?}", e),
    };

    match world.get_component::<Transform>(entity) {
        Ok(component) => println!("COMPONENT NOT REMOVED"),
        Err(e) => {}
    };

    match world.free_entity(entity) {
        Ok(_) => println!("Deleted entity"),
        Err(e) => println!("{:?}", e),
    };

    let entity = world.create_entity();
    println!("Created entity: {:?}", entity.id);
    world
        .add_component::<Transform>(entity, transform.clone())
        .unwrap();

    let transform_view = world.get_component::<Transform>(entity);

    println!("View: {:?}", transform_view);

    let mut transform_view_mut: TransformViewMut =
        match world.get_component_mut::<Transform>(entity) {
            Ok(view) => view,
            Err(e) => {
                println!("{:?}", e);
                return;
            }
        };

    transform_view_mut.set_position(DVec3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    });
    // transform_view_mut.position.x = 1.0;
    // transform_view_mut;

    println!("ViewMut: {:?}", transform_view_mut);

    let transform_view = world.get_component::<Transform>(entity);

    println!("View after: {:?}", transform_view);

    println!("*** Deleting entity without deleting component, to test handling");

    match world.free_entity(entity) {
        Ok(_) => println!("Deleted entity"),
        Err(e) => println!("{:?}", e),
    };

    let transform_view = world.get_component::<Transform>(entity);

    println!("View: {:?}", transform_view);
}

#[derive(wharf_macros::Component, Clone)]
#[soa]
pub struct Transform {
    position: glam::DVec3,
    rotation: glam::DQuat,
    scale: glam::DVec3,
}
