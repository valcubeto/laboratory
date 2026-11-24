// It gets really noisy when prototyping.
#![allow(dead_code)]

mod common;
mod args;
mod file_buffer;
mod themes;
mod editor;

use crate::common::*;
use editor::Editor;

fn main() -> anyhow::Result<()> {
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return error!("stdin and stdout should refer to a terminal (you're likely using pipelines)");
    }

    let mut editor = Editor::new()?;

    // loop {
        editor.render()?;
        std::thread::sleep(std::time::Duration::from_secs(10));
        // if editor.process_key()? {
        //     break;
        // }
    // }

    Ok(())
}
