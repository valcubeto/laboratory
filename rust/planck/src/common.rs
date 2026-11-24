#[macro_use]
mod _private {
    #[macro_export]
    /// Construct an `anyhow::Error`.
    macro_rules! error {
        ($($fmt:expr),+) => {{
            // This function succeeds even if raw mode was not enabled.
            crossterm::terminal::disable_raw_mode()?;
            Err(anyhow::Error::msg(format!($($fmt),+)))
        }};
    }

    #[macro_export]
    /// Define string constants in a C style, where contiguous strings are concatenated.
    macro_rules! define_str {
        ($($NAME:ident = $($value:expr)+;)+) => {
            $( pub const $NAME: &str = concat!($($value),+); )+
        };
    }
}

#[allow(unused_imports)]
pub use {
    error,
    define_str,
    std::{
        ops::Range,
        borrow::Cow,
        io::{
            self,
            Write,
            Read,
            IsTerminal,
            stdin,
            stdout,
            stderr,
        },
        process::{
            exit,
            id as pid,
        },
        fmt::{
            self,
            Display,
            Debug,
            Formatter,
        },
    },
    anyhow::{
        Context
    },
    crossterm::{
        ExecutableCommand,
        QueueableCommand,
        SynchronizedUpdate,
        terminal,
        cursor,
        style::{
            Color,
            Stylize,
            Attributes,
            Attribute,
        },
    },
};
