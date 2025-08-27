use std::io::{stdout, Write};
use crate::proto::MemoryDump;

use crossterm::{
    execute,
    cursor::MoveTo,
    event::{self, Event, KeyCode},
    terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType},
};

pub enum UserAction {
    Quit,
    MoveUp,
    MoveDown,
    None,
}

// Raw mode lifecycle
pub fn enable_terminal_raw_mode() -> std::io::Result<()> {
    enable_raw_mode()
}

pub fn disable_terminal_raw_mode() -> std::io::Result<()> {
    disable_raw_mode()
}

pub fn read_user_input() -> std::io::Result<UserAction> {
    if let Event::Key(event) = event::read()? {
        let action = match event.code {
            KeyCode::Up => UserAction::MoveUp,
            KeyCode::Down => UserAction::MoveDown,
            KeyCode::Char('q') | KeyCode::Char('Q') => UserAction::Quit,
            _ => UserAction::None,
        };
        Ok(action)
    } else {
        Ok(UserAction::None)
    }
}

pub fn clear_and_reset() -> Result<()> {
    execute!(stdout(), Clear(ClearType::All), MoveTo(0, 0))
}

pub fn render_memory_dump(dump: &MemoryDump) ->std::io::Result<()> {
    println_aligned!("{}", dump.status);

    println_aligned!(
        "Region [{}] 0x{:X} - 0x{:X} | Name: {}",
        dump.region_index,
        dump.region_start,
        dump.region_end,
        dump.region_name
    );

    for line in dump.lines.iter() {
        let clean = line.trim_end_matches(&['\r', '\n'][..]);
        println_aligned!("{}", clean)
    }
}
