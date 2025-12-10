use std::collections::VecDeque;

use bevy::prelude::*;
use rand::{self, seq::SliceRandom};

use crate::constants::*;

#[derive(Component, Copy, Clone, Debug, PartialEq)]
pub enum Tetromino {
    I,
    J,
    L,
    O,
    S,
    Z,
    T,
}

#[derive(Resource, Deref, DerefMut)]
pub struct Bag(VecDeque<Tetromino>);

impl Bag {
    pub fn new() -> Bag {
        Bag(VecDeque::<Tetromino>::new())
    }
    fn refill(&mut self) {
        let mut tetrominoes = vec![
            Tetromino::I,
            Tetromino::J,
            Tetromino::L,
            Tetromino::O,
            Tetromino::S,
            Tetromino::Z,
            Tetromino::T,
        ];
        tetrominoes.shuffle(&mut rand::rng());
        self.extend(tetrominoes);
    }
    pub fn take_next(&mut self) -> Tetromino {
        if self.len() <= SHOW_NEXT_TETROMINOES {
            self.refill();
        };
        self.pop_front().unwrap()
    }
    pub fn peek_queue(&self) -> Vec<Tetromino> {
        self.range(..SHOW_NEXT_TETROMINOES).copied().collect()
    }
}

impl Tetromino {
    pub fn spawn(&self, commands: &mut Commands) {
        let root = (
            *self,
            // Transform::from_translation(Vec3::new(
            //     -BLOCK_SIZE / 2.0,
            //     BLOCK_SIZE / 2.0 + BLOCK_SIZE * 10.0,
            //     10.0,
            // )),
            Transform::from_translation(Vec3::new(0.0, BLOCK_SIZE * 11.0, 10.0)),
            Visibility::Visible,
        );
        commands.spawn(root).with_children(|parent| {
            let (blocks, color) = self.get_bundle();
            for block in blocks {
                parent.spawn((
                    base_block(color),
                    Transform::from_translation(block.extend(0.0) * BLOCK_SIZE),
                ));
            }
            parent.spawn((
                Sprite::from_color(Color::srgb(0.5, 0.0, 0.5), Vec2::new(10.0, 10.0)),
                Transform::from_translation(Vec3::new(0.0, 0.0, 20.0)),
            ));
        });
    }
    fn get_bundle(&self) -> (Vec<Vec2>, Color) {
        match self {
            Tetromino::I => (
                // Retry with half offsets ?
                vec![
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(2.0, 0.0),
                ],
                Color::srgb(0.0, 1.0, 1.0),
            ),
            Tetromino::J => (
                vec![
                    Vec2::new(-1.0, 1.0),
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                ],
                Color::srgb(0.0, 0.0, 1.0),
            ),
            Tetromino::L => (
                vec![
                    Vec2::new(1.0, 1.0),
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                ],
                Color::srgb(1.0, 0.65, 0.0),
            ),
            Tetromino::O => (
                vec![
                    Vec2::new(-0.5, -0.5),
                    Vec2::new(0.5, -0.5),
                    Vec2::new(0.5, 0.5),
                    Vec2::new(-0.5, 0.5),
                ],
                Color::srgb(1.0, 1.0, 0.0),
            ),
            Tetromino::S => (
                vec![
                    Vec2::new(0.0, 0.0),
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 1.0),
                    Vec2::new(1.0, 1.0),
                ],
                Color::srgb(0.0, 1.0, 0.0),
            ),
            Tetromino::T => (
                vec![
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(-1.0, 0.0),
                    Vec2::new(0.0, 1.0),
                ],
                Color::srgb(1.0, 0.0, 1.0),
            ),
            Tetromino::Z => (
                vec![
                    Vec2::new(0.0, 0.0),
                    Vec2::new(1.0, 0.0),
                    Vec2::new(0.0, 1.0),
                    Vec2::new(-1.0, 1.0),
                ],
                Color::srgb(1.0, 0.0, 0.0),
            ),
        }
    }
}

fn base_block(color: Color) -> impl Bundle {
    (Sprite::from_color(color, Vec2::new(BLOCK_SIZE, BLOCK_SIZE)),)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_bag() -> Bag {
        let mut bag = Bag(VecDeque::new());
        bag.refill();
        bag
    }

    #[test]
    fn bag_refill_adds_7_pieces() {
        let mut bag = Bag(VecDeque::new());
        assert!(bag.is_empty());
        bag.refill();
        assert_eq!(bag.len(), 7);
    }

    #[test]
    fn take_next_removes_piece() {
        let mut bag = make_bag();
        let before_len = bag.len();
        let piece = bag.take_next();
        assert!(matches!(
            piece,
            Tetromino::I
                | Tetromino::J
                | Tetromino::L
                | Tetromino::O
                | Tetromino::S
                | Tetromino::Z
                | Tetromino::T
        ));
        assert_eq!(bag.len(), before_len - 1);
    }

    #[test]
    fn peek_queue_returns_correct_length() {
        let bag = make_bag();
        let preview = bag.peek_queue();
        assert_eq!(preview.len(), SHOW_NEXT_TETROMINOES.min(bag.len()));
    }

    #[test]
    fn bag_refills_when_too_small() {
        let mut bag = Bag(VecDeque::new());
        // take_next should trigger a refill automatically
        let piece = bag.take_next();
        assert!(matches!(
            piece,
            Tetromino::I
                | Tetromino::J
                | Tetromino::L
                | Tetromino::O
                | Tetromino::S
                | Tetromino::Z
                | Tetromino::T
        ));
        assert!(bag.len() > 0);
    }
}
