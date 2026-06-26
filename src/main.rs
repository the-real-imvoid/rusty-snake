use std::{
    io::{self, Write},
    thread,
    time::Duration,
};
use crossterm::{
    event::{poll, read, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode},
};
use rand::Rng;

fn apple(snake: &Vec<(i8, i8)>) -> (i8, i8) {
    let mut rng = rand::thread_rng();

    loop {
        let x = rng.gen_range(0..16);
        let y = rng.gen_range(0..16);

        if !snake.contains(&(x, y)) {
            return (x, y);
        }
    }
}

fn draw(snake: &Vec<(i8, i8)>, ax: i8, ay: i8, score: i16) {
    print!("\x1B[1;1H+--------------------------------+ SCORE: {}", score);

    for row in 0..16 {
        print!("\x1B[{};1H|", row + 2);

        for col in 0..16 {
            let mut drawn = false;

            // snake body
            for (i, segment) in snake.iter().enumerate() {
                if segment.0 == col && segment.1 == row {
                    if i == 0 {
                        print!("\x1b[32m██\x1b[0m"); // head
                    } else {
                        print!("\x1b[32m▓▓\x1b[0m"); // body
                    }
                    drawn = true;
                    break;
                }
            }

            if drawn {
                continue;
            }

            // apple
            if row == ay && col == ax {
                print!("\x1b[31m██\x1b[0m");
            } else {
                print!("\x1b[40m  \x1b[0m");
            }
        }

        print!("|");
    }

    print!("\x1B[18;1H+--------------------------------+");
}

fn death(score: i16)
{
    print!("\x1B[HGame Over! Score: {}\n", score);
    thread::sleep(Duration::from_secs(2));
}

fn main() {
    print!("\x1B[?1049h");
    enable_raw_mode().unwrap();
    print!("\x1B[2J\x1B[H");
    io::stdout().flush().unwrap();

    let mut snake: Vec<(i8, i8)> = vec![(0, 0)];
    let mut snake_d: i8 = 1; // 0=up 1=right 2=down 3=left
    let mut apple_x: i8 = 8;
    let mut apple_y: i8 = 8;
    let mut score: i16 = 0;

    loop {
        print!("\x1B[2J\x1B[H"); // ONLY reset

        if poll(Duration::from_millis(0)).unwrap() {
            if let Event::Key(key) = read().unwrap() {
                match key.code {
                    KeyCode::Char('w') => snake_d = 0,
                    KeyCode::Char('d') => snake_d = 1,
                    KeyCode::Char('s') => snake_d = 2,
                    KeyCode::Char('a') => snake_d = 3,
                    KeyCode::Esc => break,
                    _ => {}
                }
            }
        }

        let (head_x, head_y) = snake[0];

        let mut new_head = (head_x, head_y);

        match snake_d {
            0 => new_head.1 -= 1,
            1 => new_head.0 += 1,
            2 => new_head.1 += 1,
            3 => new_head.0 -= 1,
            _ => {}
        }

        //wrap
        new_head.0 = (new_head.0 + 16) % 16;
        new_head.1 = (new_head.1 + 16) % 16;

        if snake.contains(&new_head) {
            death(score);
            break;
        }
        snake.insert(0, new_head);
        if new_head.0 == apple_x && new_head.1 == apple_y {
            (apple_x, apple_y) = apple(&snake); // grow (don’t remove tail)
            score += 1;
        } else {
            snake.pop(); // normal movement
        }

        draw(&snake, apple_x, apple_y, score);

        io::stdout().flush().unwrap();
        let delay = 150u64.saturating_sub((score as u64) * 5);
        thread::sleep(Duration::from_millis(delay));
    }

    disable_raw_mode().unwrap();
    print!("\x1B[?1049l");
    io::stdout().flush().unwrap();
}
