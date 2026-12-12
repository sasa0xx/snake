use crate::term::*;
use Color::Rgb;
use core::time;
use rand::seq::IteratorRandom;
use std::{
    collections::{HashSet, VecDeque},
    time::Instant,
};

#[derive(Copy, Clone, PartialEq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn opposite(&self) -> Self {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

pub struct Game {
    snake: VecDeque<u32>,
    input_queue: VecDeque<Dir>,
    snake_set: HashSet<u32>,
    apple: u32,
    score: u32,
    dir: Dir,
    term: Term,
}

impl Game {
    pub fn new() -> Self {
        let mut game = Self {
            snake: VecDeque::from([420]),
            input_queue: VecDeque::new(),
            snake_set: HashSet::from([420]),
            apple: 0,
            score: 1,
            dir: Dir::Right,
            term: Term::new(),
        };
        game.spawn_apple();
        game
    }

    fn spawn_apple(&mut self) -> bool {
        let mut rng = rand::rng();
        if let Some(chosen) = (0..800)
            .filter(|tile| !Self::is_wall(*tile) && !self.snake_set.contains(tile))
            .choose(&mut rng)
        {
            self.apple = chosen;
            true
        } else {
            false
        }
    }

    fn is_wall(tile: u32) -> bool {
        let x = tile % 40;
        let y = tile / 40;
        x == 0 || x == 39 || y == 0 || y == 19
    }

    fn draw_frame(&mut self) {
        for y in 0..2 {
            for x in 0..80 {
                self.term.draw_at(x, y, " ", Color::Default, Color::Default);
            }
        }

        for tile in 0..800 {
            let screen_x = (tile % 40) * 2;
            let screen_y = (tile / 40) + 2;

            if Self::is_wall(tile) {
                self.term.draw_at(
                    screen_x,
                    screen_y,
                    "██",
                    Rgb(105, 117, 134),
                    Color::Rgb(37, 43, 53),
                );
            } else if self.snake_set.contains(&tile) {
                let color = if self.snake.front().unwrap() == &tile {
                    Rgb(106, 164, 142)
                } else {
                    Rgb(181, 255, 202)
                };
                self.term.draw_at(screen_x, screen_y, "██", color, color);
            } else if self.apple == tile {
                self.term.draw_at(
                    screen_x,
                    screen_y,
                    "██",
                    Rgb(255, 107, 107),
                    Rgb(255, 107, 107),
                );
            } else {
                self.term
                    .draw_at(screen_x, screen_y, "  ", Color::Default, Rgb(23, 27, 34));
            }
        }

        self.term.draw_at(
            70,
            0,
            &format!("score: {}", self.score),
            Rgb(230, 237, 243),
            Color::Default,
        );
        self.term.flush();
    }

    fn queue_dir(&mut self, dir: Dir) {
        let ref_dir = self.input_queue.back().copied().unwrap_or(self.dir);
        if dir != ref_dir && dir != ref_dir.opposite() && self.input_queue.len() < 2 {
            self.input_queue.push_back(dir);
        }
    }

    fn compute_next_head(&self) -> u32 {
        let cur = self.snake.front().unwrap();
        match self.dir {
            Dir::Right => cur + 1,
            Dir::Left => cur - 1,
            Dir::Up => cur - 40,
            Dir::Down => cur + 40,
        }
    }

    fn game_over(&mut self, message: &str, fr: Color) -> bool {
        self.term.erase();

        let center_x = |text: &str| 80_u32.saturating_sub(text.chars().count() as u32) / 2;

        let score_text = format!("score: {}", self.score);
        let controls = "r -> replay , q -> exit";

        self.term
            .draw_at(center_x(message), 8, message, fr, Color::Default);
        self.term.draw_at(
            center_x(&score_text),
            9,
            &score_text,
            Rgb(230, 237, 243),
            Color::Default,
        );
        self.term.draw_at(
            center_x(controls),
            12,
            controls,
            Rgb(230, 237, 243),
            Color::Default,
        );
        self.term.flush();

        let mut counter = 15;
        loop {
            if counter == 0 {
                return false;
            }
            let countdown_text = format!("exiting in: {:2}", counter);
            self.term.draw_at(
                center_x(&countdown_text),
                13,
                &countdown_text,
                Rgb(230, 237, 243),
                Color::Default,
            );
            self.term.flush();

            let keys = self.term.poll_keys(1000);
            for key in keys {
                match key {
                    Key::Char('q') => return false,
                    Key::Char('r') => {
                        self.snake = VecDeque::from([420]);
                        self.snake_set = HashSet::from([420]);
                        self.input_queue.clear();
                        self.dir = Dir::Right;
                        self.score = 1;
                        self.spawn_apple();
                        return true;
                    }
                    _ => {}
                }
            }
            counter -= 1;
        }
    }

    fn tick(&mut self) -> bool {
        if self.score == 684 {
            return self.game_over("NO LIFE??", Rgb(30, 237, 43));
        }
        if let Some(next_dir) = self.input_queue.pop_front() {
            self.dir = next_dir;
        }

        let next_head = self.compute_next_head();
        let eating = next_head == self.apple;

        if !eating {
            if let Some(tail) = self.snake.pop_back() {
                self.snake_set.remove(&tail);
            }
        }

        if Self::is_wall(next_head) || self.snake_set.contains(&next_head) {
            return self.game_over("GAME OVER", Rgb(230, 37, 43));
        }

        self.snake.push_front(next_head);
        self.snake_set.insert(next_head);

        if eating {
            self.score += 1;
            self.spawn_apple();
        }

        true
    }

    pub fn run(&mut self) {
        let tick_duration = time::Duration::from_millis(120);
        self.draw_frame();

        loop {
            let tick_start = Instant::now();

            let keys = self.term.poll_keys(tick_duration.as_millis() as i32);
            for key in keys {
                match key {
                    Key::Char('q') => return,
                    Key::Up | Key::Char('w') => self.queue_dir(Dir::Up),
                    Key::Down | Key::Char('s') => self.queue_dir(Dir::Down),
                    Key::Left | Key::Char('a') => self.queue_dir(Dir::Left),
                    Key::Right | Key::Char('d') => self.queue_dir(Dir::Right),
                    _ => {}
                }
            }

            let elapsed = tick_start.elapsed();
            if elapsed < tick_duration {
                std::thread::sleep(tick_duration - elapsed);
            }
            if !self.tick() {
                break;
            }
            self.draw_frame();
        }
    }
}
