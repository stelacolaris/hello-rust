use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use std::io::{stdout, Write};
use std::thread::sleep;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    // Grab the standard output stream
    let mut stdout = stdout();

    // Clear the screen and move cursor to the top-left
    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;

    // Our fancy ASCII art
    let ascii_art = r#"
  _   _      _ _        __        __         _     _ _ 
 | | | |    | | |       \ \      / /        | |   | | |
 | |_| | ___| | | ___    \ \ /\ / /__  _ __ | | __| | |
 |  _  |/ _ \ | |/ _ \    \ V  V / _ \| '__|| |/ _` | |
 | | | |  __/ | | (_) |    \_/\_/ (_) | |   | | (_| |_|
 \_| |_/\___|_|_|\___/           \___/|_|   |_|\__,_(_)
    "#;

    // A palette of colors to create a rainbow effect
    let colors = [
        Color::Red, 
        Color::Yellow, 
        Color::Green, 
        Color::Cyan, 
        Color::Blue, 
        Color::Magenta,
    ];

    // 1. Animate the ASCII art dropping in line-by-line with colors
    for (i, line) in ascii_art.lines().enumerate() {
        let color = colors[i % colors.len()]; // Cycle through colors
        execute!(
            stdout,
            SetForegroundColor(color),
            Print(line),
            Print("\n")
        )?;
        // Pause briefly to create a smooth drop-in animation
        sleep(Duration::from_millis(150));
    }

    // 2. Typewriter effect for the subtext
    let message = "\n  >> Initializing the next level of Rust CLIs...\n\n";
    
    // Switch to a neutral color for the text
    execute!(stdout, SetForegroundColor(Color::White))?;

    for c in message.chars() {
        execute!(stdout, Print(c))?;
        stdout.flush()?; // Force the terminal to draw the character immediately
        sleep(Duration::from_millis(40)); // Typewriter speed
    }

    // Always be polite and reset the terminal colors back to default!
    execute!(stdout, ResetColor)?;

    Ok(())
}
