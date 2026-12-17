//! A model that wears what was made elsewhere, such as in Blender.

use das_asset::{Bone, Contents, Outline, Packed, Part, write};
use das_client::Models;
use das_math::{DVec3, Quat, Vec3};
use das_render::{Body, Eye, MeshId, NoCard, Scene, bone};

const GUN: &str = "
fine 0.05
paint body 0.5 0.5 0.5
bone gun at 0 0 0
bone clip in gun at 0 -0.1 0
box gun body at 0 0 0 size 0.1 0.1 0.5
box clip body at 0 -0.1 0 size 0.05 0.1 0.05
";

/// The same gun from a file, whose bones have another order and one more.
fn file() -> Vec<u8> {
    let order = [("root", None), ("clip", Some(0)), ("gun", Some(0))];
    let bones = order.map(|(name, parent)| Bone { name: name.to_owned(), parent, at: Vec3::ZERO }).into();
    let outline = |name: &str| Outline {
        name: name.to_owned(),
        low: Vec3::new(-1.0, -1.0, -1.0),
        high: Vec3::new(1.0, 1.0, 1.0),
        errors: vec![0.0],
    };
    let mesh =
        Packed { points: vec![0; das_asset::POINT_BYTES * 3], order: vec![0, 1, 2], ..Packed::default() };
    write(&[
        Part::Contents(Contents { skins: Vec::new(), shapes: vec![outline("gun")] }),
        Part::Bones { shape: 0, bones },
        Part::Level { shape: 0, level: 0, mesh },
    ])
}

#[test]
fn a_model_wears_a_shape_and_its_bones_go_along() {
    let mut load = |_: &Packed| MeshId::default();
    let mut models = Models::coarse_only(&mut load);
    let mut gun = models.add(GUN).unwrap();
    let pack = models.pack("guns");
    gun.wear(&pack, "gun");
    let moves = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 2.0, 0.0)].map(|shift| (Quat::NONE, shift));
    let show = |bones: &[(Quat, Vec3)]| {
        let eye = Eye { turn: Quat::NONE, field_of_view: 1.0, at: DVec3::ZERO };
        let mut scene = Scene { bones: vec![bone(Quat::NONE, Vec3::Z)], ..Scene::empty(eye) };
        gun.show(
            &mut scene,
            Body { at: Vec3::new(0.0, 0.0, -3.0), ..Body::default() },
            bones.iter().copied(),
        );
        let body = scene.bodies.pop().unwrap();
        (body.mesh, body.bones.clone(), scene.bones[body.bones.start as usize..].to_vec())
    };
    // Until the file is there, everybody sees the simple one.
    let [first, second] = moves.map(|(turn, shift)| bone(turn, shift));
    assert_eq!(show(&moves), (gun.mesh, 1..3, vec![first, second]));

    pack.more(&file()).unwrap();
    let mut card = NoCard { meshes: 7, ..NoCard::default() };
    while pack.take_one(&mut card).unwrap() {}
    let (mesh, range, bones) = show(&moves);
    assert_eq!(Some(mesh), pack.mesh("gun", 3.0));
    assert_ne!(mesh, gun.mesh);
    // Each bone moves as the one with its name. The one that nobody knows stays where it is.
    assert_eq!((range, bones), (1..4, vec![bone(Quat::NONE, Vec3::ZERO), second, first]));
    // Somebody else's, that does not move, needs no bones at all.
    assert_eq!(show(&[]).1, 1..1);
}
