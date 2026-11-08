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
        if self.status == GameStatus::Playing
            && !self.direction.is_opposite(dir)
            && !self.next_direction.is_opposite(dir)
        {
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

        // Check self collision (ignoring tail tip if not eating)
        let is_eating = new_head == self.food;
        let collision_body = if is_eating {
            &self.body[..]
        } else {
            &self.body[..self.body.len() - 1]
        };

        if collision_body.contains(&new_head) {
            self.status = GameStatus::GameOver;
            return;
        }

        // Insert new head
        self.body.insert(0, new_head);

        // Check food collision
        if is_eating {
            self.score += 10;
            self.spawn_food();
        } else {
            self.body.pop();
        }
    }

    pub fn spawn_food(&mut self) {
        if self.width <= 0 || self.height <= 0 {
            return;
        }
        let total_cells = (self.width as usize) * (self.height as usize);
        if self.body.len() >= total_cells {
            // Board is completely full
            return;
        }

        let mut rng = rand::thread_rng();
        // Try random sampling up to 100 times
        for _ in 0..100 {
            let candidate = Position {
                x: rng.gen_range(0..self.width),
                y: rng.gen_range(0..self.height),
            };
            if !self.body.contains(&candidate) {
                self.food = candidate;
                return;
            }
        }

        // Deterministic fallback: find first unoccupied cell
        for y in 0..self.height {
            for x in 0..self.width {
                let candidate = Position { x, y };
                if !self.body.contains(&candidate) {
                    self.food = candidate;
                    return;
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_snake_initialization() {
        let game = SnakeGame::new(20, 15);
        assert_eq!(game.width, 20);
        assert_eq!(game.height, 15);
        assert_eq!(game.body.len(), 3);
        assert_eq!(game.score, 0);
        assert_eq!(game.status, GameStatus::NotStarted);
        assert_eq!(game.direction, Direction::Right);
    }

    #[test]
    fn test_snake_movement_on_tick() {
        let mut game = SnakeGame::new(20, 15);
        game.start();
        assert_eq!(game.status, GameStatus::Playing);

        let initial_head = game.body[0];
        game.tick();
        let new_head = game.body[0];
        assert_eq!(new_head.x, initial_head.x + 1);
        assert_eq!(new_head.y, initial_head.y);
    }

    #[test]
    fn test_opposite_direction_rejection() {
        let mut game = SnakeGame::new(20, 15);
        game.start();
        assert_eq!(game.direction, Direction::Right);

        game.change_direction(Direction::Left);
        assert_eq!(game.next_direction, Direction::Right, "Cannot reverse into self");

        game.change_direction(Direction::Up);
        assert_eq!(game.next_direction, Direction::Up, "Can turn perpendicular");
    }

    #[test]
    fn test_wall_collision() {
        let mut game = SnakeGame::new(10, 10);
        game.start();
        // Head is at x=5. Drive right until hitting wall at x=10
        for _ in 0..6 {
            game.tick();
        }
        assert_eq!(game.status, GameStatus::GameOver);
    }

    #[test]
    fn test_food_eating_and_growth() {
        let mut game = SnakeGame::new(20, 15);
        game.start();
        // Manually position food right in front of snake
        let head = game.body[0];
        game.food = Position { x: head.x + 1, y: head.y };

        game.tick();
        assert_eq!(game.score, 10);
        assert_eq!(game.body.len(), 4, "Snake must grow after eating food");
    }
}
