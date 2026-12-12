use std::{
    io::{self, Read, StdinLock, StdoutLock, Write},
    process::{Command, Stdio},
};

pub enum Color {
    Default,
    Rgb(u8, u8, u8),
}

pub enum Key {
    Char(char),
    Up,
    Down,
    Left,
    Right,
    Esc,
}

use Color::Rgb;

pub struct Term {
    stout: StdoutLock<'static>,
    stin: StdinLock<'static>,
    pending: Vec<u8>,
}

impl Term {
    pub fn new() -> Term {
        let mut stout = io::stdout().lock();
        write!(stout, "\x1B[?1049h\x1B[?25l").unwrap();
        stout.flush().unwrap();

        Term {
            stout,
            stin: io::stdin().lock(),
            pending: Vec::new(),
        }
    }

    pub fn flush(&mut self) {
        self.stout.flush().unwrap();
    }

    pub fn erase(&mut self) {
        write!(self.stout, "\x1B[2J\x1B[H").unwrap();
        self.flush();
    }

    pub fn draw_at(&mut self, x: u32, y: u32, to_draw: &str, fg: Color, bg: Color) {
        write!(self.stout, "\x1B[{};{}H", y + 1, x + 1).unwrap();

        match fg {
            Color::Default => write!(self.stout, "\x1B[39m").unwrap(),
            Rgb(r, g, b) => write!(self.stout, "\x1B[38;2;{r};{g};{b}m").unwrap(),
        }

        match bg {
            Color::Default => write!(self.stout, "\x1B[49m").unwrap(),
            Rgb(r, g, b) => write!(self.stout, "\x1B[48;2;{r};{g};{b}m").unwrap(),
        }

        write!(self.stout, "{to_draw}\x1B[0m").unwrap();
    }

    pub fn initialize_game(&mut self) {
        self.erase();
        for y in 0..22 {
            for x in 0..40 {
                if (x == 0 && y > 1) || (x == 39 && y > 1) || y == 2 || y == 21 {
                    self.draw_at(x, y, "█", Rgb(105, 117, 134), Color::Rgb(37, 43, 53));
                } else if x == 20 && y == 11 {
                    self.draw_at(x, y, "█", Rgb(181, 255, 202), Rgb(181, 255, 202));
                } else {
                    self.draw_at(x, y, " ", Color::Default, Rgb(23, 27, 34));
                }
            }
        }
        self.draw_at(30, 0, "score: 1", Rgb(230, 237, 243), Rgb(23, 27, 34));
        self.flush();

        Command::new("stty")
            .args(["raw", "-echo"])
            .stdin(Stdio::inherit())
            .stdout(Stdio::null())
            .status()
            .unwrap();
    }

    pub fn poll_keys(&mut self, timeout_ms: i32) -> Vec<Key> {
        let mut fds = [libc::pollfd {
            fd: 0,
            events: libc::POLLIN,
            revents: 0,
        }];

        let ready = unsafe { libc::poll(fds.as_mut_ptr(), 1, timeout_ms) };

        if ready > 0 && (fds[0].revents & libc::POLLIN) != 0 {
            let mut buf = [0u8; 32];
            if let Ok(n) = self.stin.read(&mut buf) {
                self.pending.extend_from_slice(&buf[..n]);
            }
        } else if self.pending == [27] {
            self.pending.clear();
            return vec![Key::Esc];
        }

        let mut keys = Vec::new();
        let mut i = 0;

        while i < self.pending.len() {
            if self.pending[i] == 27 {
                if i + 1 >= self.pending.len() {
                    break;
                }

                if self.pending[i + 1] == b'[' || self.pending[i + 1] == b'O' {
                    let mut end = i + 2;
                    while end < self.pending.len() && !(0x40..=0x7E).contains(&self.pending[end]) {
                        end += 1;
                    }

                    if end >= self.pending.len() {
                        break;
                    }

                    if end == i + 2 && self.pending[i + 1] == b'[' {
                        match self.pending[i + 2] {
                            b'A' => keys.push(Key::Up),
                            b'B' => keys.push(Key::Down),
                            b'C' => keys.push(Key::Right),
                            b'D' => keys.push(Key::Left),
                            _ => {}
                        }
                    }
                    i = end + 1;
                } else {
                    keys.push(Key::Esc);
                    i += 1;
                }
            } else {
                keys.push(Key::Char(self.pending[i] as char));
                i += 1;
            }
        }

        self.pending.drain(..i);
        keys
    }
}

impl Drop for Term {
    fn drop(&mut self) {
        let _ = write!(self.stout, "\x1B[?1049l\x1B[?25h\x1B[0m");
        let _ = self.stout.flush();
        let _ = Command::new("stty")
            .arg("sane")
            .stdout(Stdio::null())
            .status();
    }
}
