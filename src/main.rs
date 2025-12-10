use bevy::transform;
use std::ops::Not;
use tet_rs::tetrominoes::Tetromino;
use tet_rs::ui::ui_setup;
use tet_rs::{constants::*, tetrominoes::Bag};

use bevy::{
    math::bounding::{Aabb2d, BoundingCircle, IntersectsVolume},
    prelude::*,
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                // resolution: [600.0, 1200.0].into(),
                title: "tet-rs".to_string(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(BACKGROUND_COLOR))
        .insert_resource(Bag::new())
        // .insert_resource(Time::<Fixed>::from_hz(60.0))
        // .insert_resource(Score(0))
        // .insert_resource(Playfield(
        //     [[PlayfieldCell {
        //         color: None,
        //         filled: false,
        //     }; 20]; 10],
        // ))
        .add_systems(Startup, (ui_setup, setup))
        .add_systems(Update, (spawn_shape, handle_player_input).chain())
        // .add_systems(
        //     Update,
        //     (refill_shape_bag, spawn_shape, draw_playfield).chain(),
        // )
        // .add_systems(Update, (handle_player_input, update_scoreboard))
        .run();
    // test movement, collision, gravity with a single block
}

fn draw_playfield(mut commands: Commands, mut playfield: ResMut<Playfield>) {}

fn spawn_shape(
    mut commands: Commands,
    mut bag: ResMut<Bag>,
    maybe_query: Option<Single<Entity, With<Tetromino>>>,
) {
    // Check if a piece is already active
    if maybe_query.is_some() {
        return;
    }
    // Take a shape from the bag
    // Spawn it at the top of the playfield
    // bag.take_next().spawn(&mut commands);
    Tetromino::I.spawn(&mut commands);
}

#[derive(Component, Clone, Copy)]
struct PlayfieldCell {
    color: Option<Color>,
    filled: bool,
}

#[derive(Resource, Deref)]
struct Playfield([[PlayfieldCell; 20]; 10]);

#[derive(Component)]
struct CollisionEvent;

#[derive(Component, Default)]
struct Collider;

#[derive(Component)]
#[require(Sprite, Transform, Collider)]
struct Wall;

enum WallLocation {
    Top,
    Right,
    Bottom,
    Left,
}

// impl WallLocation {
//     fn position(&self) -> Vec2 {
//         match self {
//             WallLocation::Top => TOP_WALL,
//             WallLocation::Right => RIGHT_WALL,
//             WallLocation::Bottom => BOTTOM_WALL,
//             WallLocation::Left => LEFT_WALL,
//         }
//     }

//     fn size(&self) -> Vec2 {
//         match self {
//             WallLocation::Left | WallLocation::Right => {
//                 Vec2::new(BLOCK_SIZE, PLAYFIELD_HEIGHT + BLOCK_SIZE)
//             }
//             WallLocation::Top | WallLocation::Bottom => {
//                 Vec2::new(PLAYFIELD_WIDTH + BLOCK_SIZE, BLOCK_SIZE)
//             }
//         }
//     }
// }

// impl Wall {
//     fn new(commands: &mut Commands, location: WallLocation) {
//         let (length, horizontal) = match location {
//             WallLocation::Top | WallLocation::Bottom => (PLAYFIELD_WIDTH + 2.0, true),
//             _ => (PLAYFIELD_HEIGHT + 1.0, false),
//         };
//         commands
//             .spawn((
//                 Wall,
//                 Collider,
//                 Transform::from_translation(location.position().extend(0.0)),
//             ))
//             .with_children(|parent| {
//                 for i in 0..length as usize {
//                     parent.spawn((
//                         base_block(WALL_COLOR),
//                         Transform::from_translation(Vec3::new(
//                             horizontal.then_some(i as f32 * BLOCK_SIZE).unwrap_or(0.0),
//                             horizontal
//                                 .not()
//                                 .then_some(i as f32 * BLOCK_SIZE)
//                                 .unwrap_or(0.0),
//                             0.0,
//                         )),
//                     ));
//                 }
//             });
//     }
// fn new(location: WallLocation) -> impl Bundle {
//     (
//         Wall,
//         // Sprite::from_color(WALL_COLOR, Vec2::ONE),
//         Transform {
//             translation: location.position().extend(0.0),
//             // scale: location.size().extend(1.0),
//             ..default()
//         },
//     )
// }
// }

#[derive(Resource, Deref, DerefMut)]
struct Score(u64);

#[derive(Component)]
struct ScoreboardUi;

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    asset_server: Res<AssetServer>,
) {
    // Camera
    commands.spawn(Camera2d);

    // Sound
    // TODO

    // Tests
    // commands.spawn((
    //     Sprite {
    //         color: Color::srgb(0.5, 0.0, 0.5),
    //         ..default()
    //     },
    //     Transform {
    //         translation: Vec3::new(0.0, 0.0, 20.0),
    //         scale: Vec3::new(10.0, 10.0, 0.0),
    //         ..default()
    //     },
    // ));

    // Scoreboard
    // commands.spawn((
    //     Text::new("Score: "),
    //     TextFont {
    //         font_size: SCOREBOARD_FONT_SIZE,
    //         ..default()
    //     },
    //     TextColor(TEXT_COLOR),
    //     ScoreboardUi,
    //     Node {
    //         position_type: PositionType::Absolute,
    //         top: SCOREBOARD_TEXT_PADDING,
    //         left: SCOREBOARD_TEXT_PADDING,
    //         ..default()
    //     },
    //     children![(
    //         TextSpan::default(),
    //         TextFont {
    //             font_size: SCOREBOARD_FONT_SIZE,
    //             ..default()
    //         },
    //         TextColor(SCORE_COLOR),
    //     )],
    // ));

    // commands.spawn(shape_t());
}

fn update_scoreboard(
    score: Res<Score>,
    score_root: Single<Entity, (With<ScoreboardUi>, With<Text>)>,
    mut writer: TextUiWriter,
) {
    *writer.text(*score_root, 1) = score.to_string();
}

fn base_block(color: Color) -> impl Bundle {
    (Sprite::from_color(color, Vec2::new(BLOCK_SIZE, BLOCK_SIZE)),)
}

fn handle_player_input(
    time: Res<Time>,
    mut transform: Single<&mut Transform, With<Tetromino>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::ArrowUp) {
        transform.rotate_z(f32::to_radians(-90.0));
    };
    if keyboard_input.just_pressed(KeyCode::ArrowRight) {
        let translation_delta = Vec3::X * BLOCK_SIZE;
        transform.translation += translation_delta;
    };
    if keyboard_input.just_pressed(KeyCode::ArrowLeft) {
        let translation_delta = Vec3::X * BLOCK_SIZE;
        transform.translation -= translation_delta;
    };
    if keyboard_input.just_pressed(KeyCode::ArrowDown) {
        let translaion_delta = Vec3::Y * BLOCK_SIZE;
        transform.translation -= translaion_delta;
    };

    // Bound to playfield bounds
}

fn shape_t() -> impl Bundle {
    (
        Tetromino::T,
        Transform::from_translation(Vec3::new(0.0, 0.0, 1.0)),
        Visibility::Visible,
        children![
            (
                base_block(Color::srgb(1.0, 0.0, 0.0)),
                Transform::from_translation(Vec3::new(-BLOCK_SIZE, 0.0, 0.0)),
            ),
            (
                base_block(Color::srgb(1.0, 0.0, 0.0)),
                Transform::from_translation(Vec3::ZERO)
            ),
            (
                base_block(Color::srgb(1.0, 0.0, 0.0)),
                Transform::from_translation(Vec3::new(BLOCK_SIZE, 0.0, 0.0))
            ),
            (
                base_block(Color::srgb(1.0, 0.0, 0.0)),
                Transform::from_translation(Vec3::new(0.0, BLOCK_SIZE, 0.0))
            )
        ],
    )
}

fn check_for_collisions(
    mut commands: Commands,
    shape_query: Single<&Transform, With<Tetromino>>,
    collider_query: Query<(Entity, &Transform, Option<&Wall>), With<Collider>>,
) {
    let shape_transform = shape_query.into_inner();

    for (collider_entity, collider_transform, maybe_wall) in &collider_query {
        let bounding_box = Aabb2d::new(
            collider_transform.translation.truncate(),
            collider_transform.scale.truncate() / 2.0,
        );
        let shape = BoundingCircle::new(
            shape_transform.translation.truncate(),
            BLOCK_SIZE * 3.0 / 2.0,
        );
        if shape.intersects(&bounding_box) {}
    }
}
