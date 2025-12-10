use bevy::prelude::*;

pub fn ui_setup(mut commands: Commands) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(20.0),
                    max_width: Val::Px(32.0 * 10.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|left| {
                left.spawn((
                    Text::new("Left Panel\nPlaceholder Text"),
                    TextFont::from_font_size(18.0),
                    TextColor::BLACK,
                    TextLayout::new_with_justify(JustifyText::Center),
                ));
            });

            root.spawn((
                Node {
                    display: Display::Grid,
                    grid_template_columns: vec![GridTrack::auto(); 10],
                    grid_template_rows: vec![GridTrack::auto(); 20],
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BorderColor(Color::BLACK),
                BackgroundColor(Color::NONE),
            ))
            .with_children(|grid| {
                for _ in 0..10 * 20 {
                    grid.spawn((
                        Node {
                            width: Val::Px(32.0),
                            height: Val::Px(32.0),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BorderColor(Color::BLACK),
                        BackgroundColor(Color::NONE),
                    ));
                }
            });

            root.spawn((
                Node {
                    width: Val::Percent(20.0),
                    max_width: Val::Px(32.0 * 10.0),
                    height: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(8.0)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|right| {
                right.spawn((
                    Text::new("Right Panel\nPlaceholder Text"),
                    TextFont::from_font_size(18.0),
                    TextColor::BLACK,
                    TextLayout::new_with_justify(JustifyText::Center),
                ));
            });
        });

    // commands.spawn((
    //     Sprite::from_color(Color::srgb(1.0, 0.0, 0.0), Vec2::new(32.0, 32.0)),
    //     Transform::from_translation(Vec3::new(16.0, 16.0, 0.0)),
    // ));
}
