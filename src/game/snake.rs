//! Deterministic 60 FPS Snake game simulation.

use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub fn is_opposite(&self, other: Direction) -> bool {
        matches!(
            (*self, other),
            (Direction::Up, Direction::Down)
                | (Direction::Down, Direction::Up)
                | (Direction::Left, Direction::Right)
                | (Direction::Right, Direction::Left)
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameStatus {
    NotStarted,
    Playing,
    Paused,
    GameOver,
}

#[derive(Debug, Clone)]
pub struct SnakeGame {
    pub width: i16,
    pub height: i16,
    pub body: Vec<Position>,
    pub direction: Direction,
    pub next_direction: Direction,
    pub food: Position,
    pub score: u32,
    pub status: GameStatus,
}

impl SnakeGame {
    pub fn new(width: i16, height: i16) -> Self {
        let start_x = width / 2;
        let start_y = height / 2;
        let body = vec![
            Position { x: start_x, y: start_y },
            Position { x: start_x - 1, y: start_y },
            Position { x: start_x - 2, y: start_y },
        ];

        let mut game = Self {
            width,
            height,
            body,
            direction: Direction::Right,
            next_direction: Direction::Right,
            food: Position { x: 0, y: 0 },
            score: 0,
            status: GameStatus::NotStarted,
        };
        game.spawn_food();
        game
    }

    pub fn start(&mut self) {
        if self.status == GameStatus::NotStarted || self.status == GameStatus::GameOver {
            self.reset();
            self.status = GameStatus::Playing;
        } else if self.status == GameStatus::Paused {
            self.status = GameStatus::Playing;
        }
    }

    pub fn toggle_pause(&mut self) {
        self.status = match self.status {
            GameStatus::Playing => GameStatus::Paused,
            GameStatus::Paused => GameStatus::Playing,
            other => other,
        };
    }

    pub fn change_direction(&mut self, dir: Direction) {
        if self.status == GameStatus::Playing && !self.direction.is_opposite(dir) {
            self.next_direction = dir;
        }
    }

    pub fn tick(&mut self) {
        if self.status != GameStatus::Playing {
            return;
        }

        self.direction = self.next_direction;
        let head = self.body[0];
        let new_head = match self.direction {
            Direction::Up => Position { x: head.x, y: head.y - 1 },
            Direction::Down => Position { x: head.x, y: head.y + 1 },
            Direction::Left => Position { x: head.x - 1, y: head.y },
            Direction::Right => Position { x: head.x + 1, y: head.y },
        };

        // Check wall collision
        if new_head.x < 0 || new_head.x >= self.width || new_head.y < 0 || new_head.y >= self.height {
            self.status = GameStatus::GameOver;
            return;
        }

        // Check self collision
        if self.body.contains(&new_head) {
            self.status = GameStatus::GameOver;
            return;
        }

        // Insert new head
        self.body.insert(0, new_head);

        // Check food collision
        if new_head == self.food {
            self.score += 10;
            self.spawn_food();
        } else {
            self.body.pop();
        }
    }

    pub fn spawn_food(&mut self) {
        let mut rng = rand::thread_rng();
        loop {
            let candidate = Position {
                x: rng.gen_range(0..self.width),
                y: rng.gen_range(0..self.height),
            };
            if !self.body.contains(&candidate) {
                self.food = candidate;
                break;
            }
        }
    }

    pub fn reset(&mut self) {
        let start_x = self.width / 2;
        let start_y = self.height / 2;
        self.body = vec![
            Position { x: start_x, y: start_y },
            Position { x: start_x - 1, y: start_y },
            Position { x: start_x - 2, y: start_y },
        ];
        self.direction = Direction::Right;
        self.next_direction = Direction::Right;
        self.score = 0;
        self.status = GameStatus::Playing;
        self.spawn_food();
    }
}
