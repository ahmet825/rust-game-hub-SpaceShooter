//2D Space shooter game

use bevy::prelude::*;
use bevy::ui_widgets::Button;
use bevy::{
    picking::hover::Hovered,
    ui_widgets::{observe, Activate},
};
use rand::Rng;      // rand 0.10'da bu trait artık yok
use rand::RngExt;   // rand-0.10.4/src/lib.rs:72 -> pub use rng::{Fill, RngExt};
//Components
#[derive(Component)]
pub struct MenuRoot;

#[derive(Component)]
pub struct MenuButton;

#[derive(Component)]
pub struct Player;

#[derive(Component)]
pub struct Enemy;

#[derive(Component)]
pub struct Bullet;

#[derive(Component)]
pub struct Velocity(Vec2);

#[derive(Component)]
enum HUD{
    Score,
    Hint,
    GameOver,
}

#[derive(States, Default, Copy, Clone, Debug, PartialEq, Eq, Hash)]
enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

//RESOURCES
#[derive(Resource)]
struct GameTimer(Timer);

#[derive(Resource)]
pub struct GameOver(bool);

#[derive(Resource,Default)]
pub struct EnemyTimer(Timer);

#[derive(Resource,Default)]
pub struct Score{
    value:u32
}

//Window
const ARENA_W:f32=1280.0;
const ARENA_H:f32=720.0; 

//HUD

//configurations
//Player
const PLAYER_SPEED:f32=450.0;
const PLAYER_LIFE:u32=5;
const PLAYER_RADİUS:f32=40.0;

//Enemy
const ENEMY_SPEED:f32=70.0;
const ENEMY_HEALTH:f32=500.0;
const ENEMY_RADIUS:f32=40.0;
const ENEMY_NUMBER:i32=150;
//Bullet
const BULLET_SPEED:f32=500.0;
const BULLET_DAMAGE:f32=300.0;

//Collision
const COLLISION_DISTANCE: f32 = 30.0;

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn despawn_menu(mut commands: Commands, menu: Query<Entity, With<MenuRoot>>) {
    for entity in &menu {
        commands.entity(entity).despawn(); // çocukları (düğmeler) da siler
    }
}

fn show_menu(mut commands: Commands) {
    
    commands.spawn((
        MenuRoot,
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: px(15),
            ..default()
        },
        BackgroundColor(Color::srgb(0.01, 0.2, 0.015)),
        
    ))
    .with_children(|menu| {

        // YENİ OYUN
        menu.spawn((
            Button,
            MenuButton,
            Hovered::default(),
            Node {
                width: px(200),
                height: px(50),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.4, 0.1, 0.2)),
            observe(
            |_:On<Activate>,
                mut next_state:ResMut<NextState<GameState>>|{
                    info!("tıklandı");
                    next_state.set(GameState::Playing);
                }

        )
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("Yeni Oyun"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                }
            ));
        });

        // ÇIKIŞ
        menu.spawn((
            Button,
            MenuButton,
            Hovered::default(),
            Node {
                width: px(200),
                height: px(50),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.4, 0.1, 0.1)),
            observe(
            |_: On<Activate>,
                mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                }
            ),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new("CİKİS"),
                TextFont {
                    font_size: FontSize::Px(24.0),
                    ..default()
                }
            ));
        });

    });
}

fn menu_hover(
    mut buttons: Query<
        (&Hovered, &mut BackgroundColor),
        With<MenuButton>
    >,
) {
    for (hovered, mut color) in &mut buttons {
        if hovered.get() {
            *color = BackgroundColor(Color::srgb(0.8, 0.8, 0.2));
        } else {
            *color = BackgroundColor(Color::srgb(0.4, 0.1, 0.2));
        }
    }
}

fn setup_scene(mut commands: Commands,
    asset_server: Res<AssetServer>
){
    //Camera
      
    //Background
    let background=asset_server.load("kenney/bg_blue.png");
    commands.spawn((
        Sprite{
            image:background,
            custom_size:Some(Vec2::new(ARENA_W,ARENA_H)),
            ..default()
        },
        Transform::from_xyz(0.0,0.0,-100.0),
    ));
    //player
    let player=asset_server.load("kenney/player_ship_blue.png");
    commands.spawn((
        Sprite{
            image:player,
            custom_size:Some(Vec2::splat(PLAYER_RADİUS)),
            ..default()
        },
        Transform::from_xyz(0.0,(-ARENA_H as f32)/2.0 + 60.0,0.0),
        Player,
        
    ));
    
}

fn player_move(
    mut players: Query<&mut Transform, With<Player>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    gameover: Res<GameOver>,
) {
    if gameover.0 {
        return;
    }

    let mut direction = Vec2::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }

    if keyboard.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }

    if keyboard.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }

    if direction.length_squared() > 0.0 {
        direction = direction.normalize();
    }

    for mut transform in &mut players {
        transform.translation.x +=
            direction.x * PLAYER_SPEED * time.delta_secs();

        transform.translation.y +=
            direction.y * PLAYER_SPEED * time.delta_secs();
    }
}
fn clamp(
    mut players:Query<&mut Transform, With<Player>>,
    gameover:Res<GameOver>,
){
    if gameover.0 {
        return;
    }
    for mut transform in &mut players{
        transform.translation.x = transform.translation.x.clamp(
            -ARENA_W / 2.0 + PLAYER_RADİUS / 2.0 as f32,
            ARENA_W /2.0 - PLAYER_RADİUS / 2.0 as f32 ,
        );

        transform.translation.y = transform.translation.y.clamp(
            -ARENA_H / 2.0 + PLAYER_RADİUS / 2.0 as f32,
            ARENA_H /2.0 - PLAYER_RADİUS / 2.0 as f32 ,
       );
       
    }
}

fn spawn_bullet(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    players: Query<&Transform, With<Player>>,
    time: Res<Time>,
    mut game_timer: ResMut<GameTimer>,
) {
    game_timer.0.tick(time.delta());

    if !game_timer.0.just_finished() {
        return;
    }

    let bullets = asset_server.load("kenney/laser_blue.png");

    for transform in &players {
        commands.spawn((
            Bullet,
            Velocity(Vec2::new(0.0, BULLET_SPEED)),
            Sprite {
                image: bullets.clone(),
                ..default()
            },
            Transform::from_xyz(
                transform.translation.x,
                transform.translation.y + 30.0,
                0.0,
            ),
        ));
    }
}
fn apply_velocity(mut query: Query<(&mut Transform, &Velocity)>, time: Res<Time>) {
    for (mut transform, velocity) in &mut query {
        transform.translation += velocity.0.extend(0.0) * time.delta_secs();
    }
}


fn spawn_enemy(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut timer: ResMut<EnemyTimer>,
    enemies: Query<(), With<Enemy>>,
) {
    
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    if enemies.iter().count() >= ENEMY_NUMBER as usize {
        return;
    }

    
    let path = if rand::random_range(0..2) == 0 {
        "kenney/enemy_blue2.png"
    } else {
        "kenney/enemy_green1.png"
    };

    commands.spawn((
        Enemy,
        Sprite {
            image: asset_server.load(path),
    
            custom_size: Some(Vec2::splat(ENEMY_RADIUS * 2.0)),
            ..default()
        },
        Transform::from_xyz(
    
            rand::random_range(-ARENA_W / 2.0 + ENEMY_RADIUS..ARENA_W / 2.0 - ENEMY_RADIUS),
    
            ARENA_H / 2.0 + ENEMY_RADIUS,
            0.0,
        ),
    
        Velocity(Vec2::new(0.0, -ENEMY_SPEED)),
    ));
}

fn collision(
    mut commands:Commands,
    enemies: Query<(Entity,&Transform), With<Enemy>>,
    bullets: Query<(Entity,&Transform), With<Bullet>>,
){
    for (bullet_entity, bullet_transform) in &bullets {
        for (enemy_entity, enemy_transform) in &enemies {
             let distance=enemy_transform.translation.distance(bullet_transform.translation);
             if distance <COLLISION_DISTANCE{
                commands.entity(enemy_entity).despawn();
                commands.entity(bullet_entity).despawn();
            }
        }
    }
}
fn main() {
    App::new()
    .add_plugins(DefaultPlugins)
    .init_state::<GameState>()
    .insert_resource(Score { value: 100 })
    .insert_resource(GameOver(false))
    .insert_resource(GameTimer(
    Timer::from_seconds(0.5, TimerMode::Repeating)
    ))
    .insert_resource(EnemyTimer(
    Timer::from_seconds(1.0, TimerMode::Repeating)
    ))
    .add_systems(Startup,setup_camera)
    .add_systems(OnEnter(GameState::Menu),show_menu)
    .add_systems(OnEnter(GameState::Playing), setup_scene)
    
    .add_systems(
        Update,
        menu_hover.run_if(in_state(GameState::Menu))
    )
    .add_systems(OnExit(GameState::Menu), despawn_menu)
    .add_systems(Update,(player_move,clamp,spawn_bullet,spawn_enemy,apply_velocity,collision)
        .run_if(in_state(GameState::Playing)))
    .run();
}
