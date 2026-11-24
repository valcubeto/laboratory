use crate::{ common::*, themes::Theme };

const SCREEN_FILL: &str = "\x1b[90m~\x1b[39m";

pub struct Editor {
    rows: u16,
    cols: u16,
    output: io::BufWriter<io::StdoutLock<'static>>,
    scroll: u16,
    /// This is used to correctly pad line numbers.
    /// Since division is a bit expensive, I prefer to cache it.
    lineno_digit_count: u8,
    theme: Theme
}

impl Editor {
    pub fn new() -> anyhow::Result<Self> {
        terminal::enable_raw_mode()?;
        let size = terminal::window_size()?;
        let mut output = io::BufWriter::new(io::stdout().lock());
        output.execute(terminal::EnterAlternateScreen)?;
        Ok(Editor {
            rows: size.rows,
            cols: size.columns,
            lineno_digit_count: digit_count(size.rows),
            output,
            scroll: 5,
            // TODO: read from config
            theme: Theme::default()
        })
    }

    pub fn set_size(&mut self, rows: u16, cols: u16) {
        self.rows = rows;
        self.cols = cols;
        self.lineno_digit_count = digit_count(rows);
    }

    #[must_use]
    pub fn render(&mut self) -> anyhow::Result<()> {
        self.move_to(0, 0)?;

        // TODO: no need to render all again
        // self.clear_all()?;

        // Can I do this using some language builtin?
        {
            let digits = self.lineno_digit_count as usize;
            let mut row = 1;
            loop {
                let lineno = (row + self.scroll).to_string();
                let lineno_padding = " ".repeat(digits.saturating_sub(lineno.len()));
                print!(
                    " {}{}  {}",
                    lineno_padding,
                    self.theme.line_number.apply_to(lineno),
                    SCREEN_FILL,
                );
                if row < self.rows {
                    print!("\r\n");
                } else {
                    break;
                }
                row += 1;
            }
        }
        self.output.flush()?;

        Ok(())
    }

    fn clear_all(&mut self) -> anyhow::Result<()> {
        self.output.queue(terminal::Clear(terminal::ClearType::All))?;
        Ok(())
    }

    fn move_to(&mut self, col: u16, row: u16) -> anyhow::Result<()> {
        self.output.queue(cursor::MoveTo(col, row))?;
        Ok(())
    }

    fn write(&mut self, data: &str) -> anyhow::Result<()> {
        self.output
            .write_all(data.as_bytes())
            .context("could not properly write stdout")
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
        let _ = self.output.execute(terminal::LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

fn digit_count(mut n: u16) -> u8 {
    let mut lineno_digits = 1;

    while n >= 10 {
        n /= 10;
        lineno_digits += 1;
    }

    lineno_digits
}
