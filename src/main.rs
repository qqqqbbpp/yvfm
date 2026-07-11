use libc::{
    ECHO, ICANON, ICRNL, ISIG, IXON, SIGWINCH, TCSAFLUSH, TIOCGWINSZ, c_int, ioctl, read,
    sigaction, tcgetattr, tcsetattr, termios, winsize,
};

use std::{
    env::current_dir,
    fs::{File, OpenOptions, read_dir},
    io::Write,
    mem::zeroed,
    os::fd::AsRawFd,
    path::Path,
    ptr::null_mut,
    sync::atomic::{AtomicBool, Ordering::Relaxed},
};

static RESIZED: AtomicBool = AtomicBool::new(false);
extern "C" fn handle_sigwinch(_: c_int) {
    RESIZED.store(true, Relaxed);
}

fn list(path: &Path) -> Vec<(String, bool)> {
    let mut entries: Vec<(String, bool)> = read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| {
            let is_dir = entry.file_type().is_ok_and(|file_type| file_type.is_dir());
            let name = entry.file_name().to_string_lossy().into_owned();
            (if is_dir { format!("/{name}") } else { name }, is_dir)
        })
        .collect();
    entries.sort_unstable_by(|a, b| (!a.1, &a.0).cmp(&(!b.1, &b.0)));
    entries
}

fn draw(list: &[(String, bool)], tty: &mut File, height: usize, y: usize, offset: usize) {
    let lines: Vec<&str> = list
        .iter()
        .skip(offset)
        .take(height)
        .map(|(name, _)| name.as_str())
        .collect();
    let output = lines.join("\n");
    let cursor = y - offset + 1;
    write!(tty, "\x1b[2J\x1b[H{output}\x1b[{cursor};1H").unwrap();
}

fn main() {
    let mut tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .unwrap();
    let tty_fd = tty.as_raw_fd();

    write!(tty, "\x1b[?1049h\x1b[?1000h").unwrap();
    let mut sa: sigaction = unsafe { zeroed() };
    sa.sa_sigaction = handle_sigwinch as *const () as usize;
    unsafe { sigaction(SIGWINCH, &raw const sa, null_mut()) };
    let mut original: termios = unsafe { zeroed() };
    unsafe { tcgetattr(tty_fd, &raw mut original) };
    let mut raw = original;
    raw.c_iflag &= !(IXON | ICRNL);
    raw.c_lflag &= !(ECHO | ICANON | ISIG);
    unsafe { tcsetattr(tty_fd, TCSAFLUSH, &raw const raw) };
    let mut ws: winsize = unsafe { zeroed() };
    unsafe { ioctl(tty_fd, TIOCGWINSZ, &mut ws) };

    let mut height = ws.ws_row as usize;
    let mut path = current_dir().unwrap();
    let mut entries = list(&path);
    let mut matches = entries.clone();
    let (mut y, mut offset) = (0, 0);
    let mut query = String::new();
    let mut buffer = [0u8; 6];

    draw(&matches, &mut tty, height, y, offset);

    loop {
        if RESIZED.swap(false, Relaxed) {
            unsafe { ioctl(tty_fd, TIOCGWINSZ, &mut ws) };
            height = ws.ws_row as usize;
            offset = offset.clamp(
                (y + 1).saturating_sub(height),
                matches.len().saturating_sub(height),
            );
            draw(&matches, &mut tty, height, y, offset);
        }

        let n = unsafe { read(tty_fd, buffer.as_mut_ptr().cast(), buffer.len()) };
        match &buffer[..n.max(0).cast_unsigned() as usize] {
            // Ctrl+C
            [3] => break,

            //    ↑            Mouse wheel up
            [27, 91, 65] | [27, 91, 77, 96, _, _] if y > 0 => {
                y -= 1;
                if y < offset {
                    offset -= 1;
                    draw(&matches, &mut tty, height, y, offset);
                } else {
                    write!(tty, "\x1b[A").unwrap();
                }
            }

            //    ↓           Mouse wheel down
            [27, 91, 66] | [27, 91, 77, 97, _, _] if y + 1 < matches.len() => {
                y += 1;
                if y >= offset + height {
                    offset += 1;
                    draw(&matches, &mut tty, height, y, offset);
                } else {
                    write!(tty, "\x1b[B").unwrap();
                }
            }

            //    →          Left mouse button
            [27, 91, 67] | [27, 91, 77, 32, _, _] => {
                if let Some((name, true)) = matches.get(y) {
                    path.push(name.trim_start_matches('/'));
                    entries = list(&path);
                    matches.clone_from(&entries);
                    query.clear();
                    (y, offset) = (0, 0);
                    draw(&matches, &mut tty, height, 0, 0);
                }
            }

            //    ←          Right mouse button
            [27, 91, 68] | [27, 91, 77, 34, _, _] => {
                if path.pop() {
                    entries = list(&path);
                    matches.clone_from(&entries);
                    query.clear();
                    (y, offset) = (0, 0);
                    draw(&matches, &mut tty, height, 0, 0);
                }
            }

            //  Characters
            [byte @ 32..=126] => {
                query.push(*byte as char);
                let q = query.to_lowercase();
                matches = entries
                    .iter()
                    .filter(|(n, _)| n.to_lowercase().contains(&q))
                    .cloned()
                    .collect();
                (y, offset) = (0, 0);
                draw(&matches, &mut tty, height, 0, 0);
            }

            // ⌫
            [127] => {
                if query.pop().is_some() {
                    let q = query.to_lowercase();
                    matches = entries
                        .iter()
                        .filter(|(n, _)| n.to_lowercase().contains(&q))
                        .cloned()
                        .collect();
                    (y, offset) = (0, 0);
                    draw(&matches, &mut tty, height, 0, 0);
                }
            }
            _ => {}
        }
    }

    unsafe { tcsetattr(tty_fd, TCSAFLUSH, &raw const original) };
    write!(tty, "\x1b[?1000l\x1b[?1049l").unwrap();
    println!("{}", path.display());
}
