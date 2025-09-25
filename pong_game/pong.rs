use std::io::{self, Write};
use std::thread;
use std::time::Duration;

const WIDTH: usize = 80;
const HEIGHT: usize = 24;
const PADDLE_HEIGHT: usize = 4;
const BALL_SPEED: u64 = 50; // milliseconds

struct Game {
    ball_x: f64,
    ball_y: f64,
    ball_dx: f64,
    ball_dy: f64,
    left_paddle: usize,
    right_paddle: usize,
    left_score: u32,
    right_score: u32,
}

impl Game {
    fn new() -> Self {
        Game {
            ball_x: WIDTH as f64 / 2.0,
            ball_y: HEIGHT as f64 / 2.0,
            ball_dx: 0.5,
            ball_dy: 0.3,
            left_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            right_paddle: HEIGHT / 2 - PADDLE_HEIGHT / 2,
            left_score: 0,
            right_score: 0,
        }
    }

    fn update(&mut self) {
        // Update ball position
        self.ball_x += self.ball_dx;
        self.ball_y += self.ball_dy;

        // Ball collision with top/bottom walls
        if self.ball_y <= 0.0 || self.ball_y >= HEIGHT as f64 - 1.0 {
            self.ball_dy = -self.ball_dy;
        }

        // Ball collision with paddles
        if self.ball_x <= 2.0 {
            if self.ball_y >= self.left_paddle as f64 &&
               self.ball_y <= (self.left_paddle + PADDLE_HEIGHT) as f64 {
                self.ball_dx = -self.ball_dx;
                self.ball_dx += 0.1; // Increase speed
            } else if self.ball_x <= 0.0 {
                self.right_score += 1;
                self.reset_ball();
            }
        }

        if self.ball_x >= (WIDTH - 3) as f64 {
            if self.ball_y >= self.right_paddle as f64 &&
               self.ball_y <= (self.right_paddle + PADDLE_HEIGHT) as f64 {
                self.ball_dx = -self.ball_dx;
                self.ball_dx -= 0.1; // Increase speed
            } else if self.ball_x >= WIDTH as f64 {
                self.left_score += 1;
                self.reset_ball();
            }
        }
    }

    fn reset_ball(&mut self) {
        self.ball_x = WIDTH as f64 / 2.0;
        self.ball_y = HEIGHT as f64 / 2.0;
        self.ball_dx = if self.ball_dx > 0.0 { 0.5 } else { -0.5 };
        self.ball_dy = 0.3;
    }

    fn move_paddles(&mut self, left_up: bool, right_up: bool) {
        if left_up && self.left_paddle > 0 {
            self.left_paddle -= 1;
        }
        if !left_up && self.left_paddle < HEIGHT - PADDLE_HEIGHT {
            self.left_paddle += 1;
        }

        if right_up && self.right_paddle > 0 {
            self.right_paddle -= 1;
        }
        if !right_up && self.right_paddle < HEIGHT - PADDLE_HEIGHT {
            self.right_paddle += 1;
        }
    }

    fn render(&self) -> String {
        let mut screen = vec![vec![' '; WIDTH]; HEIGHT];

        // Draw paddles
        for i in 0..PADDLE_HEIGHT {
            if self.left_paddle + i < HEIGHT {
                screen[self.left_paddle + i][1] = '█';
                screen[self.right_paddle + i][WIDTH - 2] = '█';
            }
        }

        // Draw ball
        let ball_x = self.ball_x as usize;
        let ball_y = self.ball_y as usize;
        if ball_x < WIDTH && ball_y < HEIGHT {
            screen[ball_y][ball_x] = '●';
        }

        // Draw center line
        for y in 0..HEIGHT {
            screen[y][WIDTH / 2] = '│';
        }

        // Draw scores
        let left_score_str = format!("{}", self.left_score);
        let right_score_str = format!("{}", self.right_score);
        for (i, c) in left_score_str.chars().enumerate() {
            screen[1][WIDTH / 2 - 2 - i] = c;
        }
        for (i, c) in right_score_str.chars().enumerate() {
            screen[1][WIDTH / 2 + 2 + i] = c;
        }

        // Convert to string
        let mut result = String::new();
        for row in screen {
            for &cell in &row {
                result.push(cell);
            }
            result.push('\n');
        }
        result
    }
}

fn main() -> io::Result<()> {
    let mut game = Game::new();
    let mut stdout = io::stdout();

    println!("🎮 Pong Game - Autopoietically Generated!");
    println!("Use W/S keys for left paddle, I/K keys for right paddle");
    println!("Press 'q' to quit");

    loop {
        // Simple AI for right paddle (optional)
        let ball_center = game.ball_y;
        let paddle_center = game.right_paddle as f64 + PADDLE_HEIGHT as f64 / 2.0;

        if ball_center < paddle_center - 1.0 {
            game.move_paddles(false, true);
        } else if ball_center > paddle_center + 1.0 {
            game.move_paddles(false, false);
        }

        game.update();
        let screen = game.render();

        // Clear screen and print new frame
        print!("\x1B[2J\x1B[1;1H"); // ANSI escape to clear screen
        print!("{}", screen);
        stdout.flush()?;

        thread::sleep(Duration::from_millis(BALL_SPEED));
    }
}
