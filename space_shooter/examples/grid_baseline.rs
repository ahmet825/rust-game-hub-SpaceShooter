//! BASELINE — senin yazdığın "Grid Oyunu" (yarım kalmış haliyle).
//!
//! Bu dosya **referans** olarak duruyor: 10 iterasyonluk seriden önce
//! nereden başladığını gösterir ve her yeni özelliğin "grid oyunundan farkı"
//! net olsun diye.
//!
//! Çalıştırma:  `cargo run --example grid_baseline`
//!
//! Bevy 0.20'ye geçiş notu: bu kod **aynen** derleniyor. Tek fark, UI metninin
//! artık `TextFont`/`TextColor` component'lerini ayrı taşıması — ama `Text`
//! bunları otomatik eklediği için senin kodun aynen çalışıyor.
//!
//! (Senin eski kodundaki `GridPosition` -> `Transform` senkronizasyonu
//! `Changed<GridPosition>` filtresini doğru kullanmış: bu iyi bir alışkanlık,
//! çünkü sadece değişen varlıkları güncelliyor.)

use bevy::prelude::*;
use bevy::window::WindowResolution;
use rand::Rng;
use std::collections::HashSet;

const CELL: f32 = 40.0;
const COLS: i32 = 32;
const ROWS: i32 = 18;
const ENEMY_COUNT: usize = 10;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
struct GridPosition {
    x: i32,
    y: i32,
}

#[derive(Component)]
struct Player;

#[derive(Component)]
struct Hud;

#[derive(Component)]
struct Enemy;

#[derive(Component)]
struct Star;

#[derive(Resource)]
struct Skor(u32);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Grid Oyunu".into(),
                resolution: WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(Skor(0))
        .add_systems(Startup, spawn)
        .add_systems(
            Update,
            (move_player, clamp_player, collect, sync_transforms, update_hud).chain(),
        )
        .run();
}

/// Izgara koordinatını dünya koordinatına çevirir (ızgara ekranın ortasına oturur).
fn grid_to_world(p: GridPosition) -> Vec3 {
    Vec3::new(
        (p.x as f32 - COLS as f32 / 2.0 + 0.5) * CELL,
        (p.y as f32 - ROWS as f32 / 2.0 + 0.5) * CELL,
        0.0,
    )
}

fn random_free_cell(rng: &mut impl Rng, taken: &mut HashSet<(i32, i32)>) -> GridPosition {
    loop {
        let cell = (rng.random_range(0..COLS), rng.random_range(0..ROWS));
        if taken.insert(cell) {
            return GridPosition { x: cell.0, y: cell.1 };
        }
    }
}

fn spawn(mut commands: Commands) {
    let mut rng = rand::rng();
    let mut taken: HashSet<(i32, i32)> = HashSet::new();

    commands.spawn(Camera2d);

    // Player ortada
    let player_pos = GridPosition { x: COLS / 2, y: ROWS / 2 };
    taken.insert((player_pos.x, player_pos.y));
    commands.spawn((
        Player,
        player_pos,
        Sprite::from_color(Color::srgb(0.2, 0.6, 1.0), Vec2::splat(CELL - 4.0)),
        Transform::from_translation(grid_to_world(player_pos)),
    ));

    // Düşmanlar: her biri farklı, boş bir hücrede
    for _ in 0..ENEMY_COUNT {
        let pos = random_free_cell(&mut rng, &mut taken);
        commands.spawn((
            Enemy,
            pos,
            Sprite::from_color(Color::srgb(0.8, 0.4, 0.2), Vec2::splat(CELL - 4.0)),
            Transform::from_translation(grid_to_world(pos)),
        ));
    }

    // Yıldız
    let star_pos = random_free_cell(&mut rng, &mut taken);
    commands.spawn((
        Star,
        star_pos,
        Sprite::from_color(Color::srgb(1.0, 1.0, 0.0), Vec2::splat(CELL - 4.0)),
        Transform::from_translation(grid_to_world(star_pos)),
    ));

    // HUD
    commands.spawn((
        Hud,
        Text::new("Skor: 0"),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(8.0),
            ..default()
        },
    ));
}

fn move_player(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut GridPosition, With<Player>>,
) {
    let Ok(mut pos) = players.single_mut() else {
        return;
    };

    if keyboard.just_pressed(KeyCode::KeyW) {
        pos.y += 1; // Bevy'de Y yukarı doğru artar
    }
    if keyboard.just_pressed(KeyCode::KeyS) {
        pos.y -= 1;
    }
    if keyboard.just_pressed(KeyCode::KeyA) {
        pos.x -= 1;
    }
    if keyboard.just_pressed(KeyCode::KeyD) {
        pos.x += 1;
    }
}

fn clamp_player(mut players: Query<&mut GridPosition, With<Player>>) {
    for mut pos in &mut players {
        pos.x = pos.x.clamp(0, COLS - 1);
        pos.y = pos.y.clamp(0, ROWS - 1);
    }
}

fn collect(
    mut skor: ResMut<Skor>,
    mut player_q: Query<&mut GridPosition, (With<Player>, Without<Enemy>, Without<Star>)>,
    enemies: Query<&GridPosition, (With<Enemy>, Without<Player>, Without<Star>)>,
    mut stars: Query<&mut GridPosition, (With<Star>, Without<Player>, Without<Enemy>)>,
) {
    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    // Düşmana çarptı: skor sıfırlanır, oyuncu ortaya döner
    if enemies.iter().any(|e| *e == *player) {
        skor.0 = 0;
        *player = GridPosition { x: COLS / 2, y: ROWS / 2 };
        return;
    }

    // Yıldızı topladı: skor artar, yıldız yeni bir hücreye atlar
    if let Ok(mut star) = stars.single_mut() {
        if *star == *player {
            skor.0 += 1;

            let mut rng = rand::rng();
            loop {
                let candidate = GridPosition {
                    x: rng.random_range(0..COLS),
                    y: rng.random_range(0..ROWS),
                };
                if candidate != *player && !enemies.iter().any(|e| *e == candidate) {
                    *star = candidate;
                    break;
                }
            }
        }
    }
}

fn sync_transforms(mut query: Query<(&GridPosition, &mut Transform), Changed<GridPosition>>) {
    for (pos, mut transform) in &mut query {
        transform.translation = grid_to_world(*pos);
    }
}

fn update_hud(skor: Res<Skor>, mut hud: Query<&mut Text, With<Hud>>) {
    if !skor.is_changed() {
        return;
    }
    for mut text in &mut hud {
        text.0 = format!("Skor: {}", skor.0);
    }
}
