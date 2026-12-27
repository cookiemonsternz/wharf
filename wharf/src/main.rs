use glam::{DQuat, DVec3, dvec3};

use crate::ecs::world::World;

pub mod ecs;

fn main() {
    println!("Hello, world!");
    let mut world = World::default();
    let transform = Transform {
        position: dvec3(16., 10., 1.5),
        rotation: DQuat::IDENTITY,
        scale: DVec3::Y,
    };

    let entity = world.create_entity();
    world.add_component::<Transform>(entity, transform).unwrap();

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
}

#[derive(wharf_macros::Component)]
#[soa]
pub struct Transform {
    position: glam::DVec3,
    rotation: glam::DQuat,
    scale: glam::DVec3,
}
