use std::io::{self, Write};
use std::thread;
use std::time::Duration;

// ANSI color & style codes
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const GREEN: &str = "\x1b[32m";
const CYAN: &str = "\x1b[36m";
const BLUE: &str = "\x1b[34m";
const MAGENTA: &str = "\x1b[35m";
const WHITE: &str = "\x1b[97m";

const BG_BLACK: &str = "\x1b[40m";

fn clear_line() {
    print!("\r\x1b[2K");
    io::stdout().flush().unwrap();
}

fn sleep(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn print_rainbow(text: &str, delay_ms: u64) {
    let colors = [RED, YELLOW, GREEN, CYAN, BLUE, MAGENTA, WHITE];
    for (i, ch) in text.chars().enumerate() {
        let color = colors[i % colors.len()];
        print!("{}{}{}{}", BOLD, color, ch, RESET);
        io::stdout().flush().unwrap();
        sleep(delay_ms);
    }
}

fn spinner(message: &str, duration_ms: u64) {
    let frames = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
    let steps = duration_ms / 80;
    for i in 0..steps {
        let frame = frames[(i as usize) % frames.len()];
        print!("\r  {}{}{} {}{}{}",
            CYAN, frame, RESET,
            DIM, message, RESET
        );
        io::stdout().flush().unwrap();
        sleep(80);
    }
    clear_line();
}

fn print_box(lines: &[&str]) {
    // Calculate box width
    let max_len = lines.iter().map(|l| l.len()).max().unwrap_or(0);
    let width = max_len + 4;

    let top    = format!("╔{}╗", "═".repeat(width));
    let bottom = format!("╚{}╝", "═".repeat(width));

    println!("{}{}{}{}", BOLD, CYAN, top, RESET);
    for line in lines {
        let padding = width - line.len() - 2;
        let left  = padding / 2;
        let right = padding - left;
        println!("{}{}║{} {}{}{}{} {}║{}",
            BOLD, CYAN, RESET,
            " ".repeat(left), WHITE, line, " ".repeat(right),
            CYAN, RESET
        );
    }
    println!("{}{}{}{}", BOLD, CYAN, bottom, RESET);
}

fn type_write(text: &str, color: &str, delay_ms: u64) {
    for ch in text.chars() {
        print!("{}{}{}", color, ch, RESET);
        io::stdout().flush().unwrap();
        sleep(delay_ms);
    }
    println!();
}

fn main() {
    // Header banner
    println!();
    println!("{}{}  ╔══════════════════════════════════╗  {}", BG_BLACK, BOLD, RESET);
    println!("{}{}  ║   🦀  R U S T   L A U N C H E R  ║  {}", BG_BLACK, BOLD, RESET);
    println!("{}{}  ╚══════════════════════════════════╝  {}", BG_BLACK, BOLD, RESET);
    println!();
    sleep(400);

    // Boot sequence
    let tasks = [
        ("Initializing runtime",     300),
        ("Loading ferris modules",   400),
        ("Allocating zero memory",   350),
        ("Checking ownership rules", 450),
        ("Compiling compliments",    300),
    ];

    for (task, dur) in &tasks {
        spinner(task, *dur);
        println!("  {}✔{} {}{}{}", GREEN, RESET, DIM, task, RESET);
        sleep(60);
    }

    println!();
    sleep(300);

    // The main event
    print_box(&[
        "",
        "    Hello, World!    ",
        "",
        "  Greetings from Rust  ",
        "",
    ]);

    println!();
    sleep(200);

    // Animated rainbow title
    print!("  ");
    print_rainbow("✨  WELCOME TO THE FUTURE OF SYSTEMS PROGRAMMING  ✨", 35);
    println!();
    println!();
    sleep(200);

    // Typewriter fun facts
    let facts = [
        (YELLOW,  "⚡  Blazingly fast — zero-cost abstractions."),
        (GREEN,   "🔒  Memory safe — no GC required."),
        (MAGENTA, "🦀  Fearless concurrency built right in."),
        (CYAN,    "📦  Cargo: the package manager you deserve."),
    ];

    for (color, fact) in &facts {
        print!("  ");
        type_write(fact, color, 18);
        sleep(80);
    }

    println!();

    // Farewell
    print!("  {}{}May your lifetimes be long and your borrows be valid.{}", BOLD, WHITE, RESET);
    println!("  {}{}🦀{}", BOLD, RED, RESET);
    println!();
    sleep(100);

    println!("  {}{}[ Program exited successfully ✓ ]{}", DIM, GREEN, RESET);
    println!();
}
