# ECS

Ideally I want arrays of fields, e.g:
- Array of X Position
- Array of Y Position
- Array of Z Position

Each component has a number of fields, and some associated logic (helper functions typically, not heavy logic, which should be in the relevant system. For example, one could be updating the cached transform matrix from scale, rotation, and position on a transform component, but for example updating the position of an object by its velocity should be handled in the system).

Per field stuff makes for an incredibly awkward accessing. Ideally I would have a macro which overrides access of struct members. For example:

```rust

#[derive(Component)]
#[storage(soa)]
struct Transform {
    #[derive(aos)] // Store as an array of structs [{ x, y, z }, ...] 
                   // instead of {[x, ...], [y, ...], [z, ...]}
    position: DVec3,
    rotation: DQuat,
    scale: DVec3,
}

// ECSWorld, when adding a component, would instead have to add to a storage struct, 
// unique per component which contains the arrays of data.

struct TransformStorage {
    position: Vec<DVec3>,
    rotation: Vec<DQuat>,
    scale: Vec<DVec3>,
}

// Or, for optimal performance destructure the glam math types into individual fields. 
// This would be good to have configurable, as there are undoubtedly fields which will be 
// better optimised with per field access or with per struct access

// Access would still be possible via member access,
// while retaining the advantages of contiguous memory access
fn system_logic() {
    let transform_view: TransformView = ecs_world.get_component(id);
    println!(transform_view.position.x);

    // Or getting multiple,
    let transform_query: Query<&TransformView> = ecs_world.query::<Transform>();
    for transform_view in transform_query.iter() {
        println!(transform_view.position.x);
    }
}

// Where TransformView:
struct TransformView {
    position: &DVec3,
    rotation: &DQuat,
    scale: &DVec3,
}

struct TransformViewMut {
    position: &mut DVec3,
    rotation: &mut DQuat,
    scale: &mut DVec3,
}

// One caveat with this system is that impls on a component
// need to use the view rather than the actual component
impl TransformView {
    fn calculate_transform_matrix(&self) -> DMat4 {
        DMat4::from_scale_rotation_translation(self.scale, self.rotation, self.position);
    }
}

// In short, the user writes:
#[derive(Component)]
#[storage(soa)]
struct Transform {
    position: DVec3,
    rotation: DQuat,
    scale: DVec3,
}

// The macro generates:
struct TransformStorage {
    entities: Vec<EntityId>, // Index with field index to get entity id
    sparse: Vec<usize>, // Index with entity id to get either null or field index
    position: Vec<DVec3>,
    rotation: Vec<DQuat>,
    scale: Vec<DVec3>,
}

struct TransformView {
    position: &DVec3,
    rotation: &DQuat,
    scale: &DVec3,
}

struct TransformViewMut {
    position: &mut DVec3,
    rotation: &mut DQuat,
    scale: &mut DVec3,
}
// Macro also handles generating lookup functions, etc.

```
