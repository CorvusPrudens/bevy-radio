#![allow(clippy::precedence)]

use bevy::prelude::*;
use bevy_seedling::prelude::*;
use fdsp_host::FundspPlugin;

mod fdsp_host;
mod radio;

fn main() {
    App::default()
        .add_plugins((DefaultPlugins, SeedlingPlugin::default(), FundspPlugin))
        .add_systems(PostStartup, play_sound)
        .add_systems(Update, spinner)
        .run();
}

fn play_sound(mut commands: Commands, server: Res<AssetServer>) {
    let reverb = commands
        .spawn(FreeverbNode {
            room_size: 0.85,
            damping: 0.9,
            width: 0.9,
        })
        .id();

    // Play a sound!
    commands.spawn((
        Spinner(0.0),
        SamplePlayer::new(server.load("divine_comedy.ogg")),
        sample_effects![
            radio::radio(),
            SendNode::new(Volume::Linear(0.2), reverb),
            HrtfNode::default()
        ],
        Transform::from_xyz(2.0, 0.0, 0.0),
    ));

    commands.spawn(SpatialListener3D);
}

#[derive(Component)]
struct Spinner(f32);

fn spinner(mut spinners: Query<(&mut Spinner, &mut Transform), With<Spinner>>, time: Res<Time>) {
    for (mut spinner, mut transform) in spinners.iter_mut() {
        let spin_radius = 2.0;
        let spin_seconds = 15.0;

        let position = Vec2::new(spinner.0.cos() * spin_radius, spinner.0.sin() * spin_radius);

        transform.translation = Vec3::new(position.x, 0.0, position.y);

        spinner.0 += core::f32::consts::TAU * time.delta().as_secs_f32() / spin_seconds;
    }
}
