use crate::common::*;

pub struct CharDisplay {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
    pub dimmed: bool,
    pub underlined: bool,
    pub italic: bool,
    pub striked: bool,
}

impl CharDisplay {
    pub fn apply_to<T: Stylize>(&self, x: T) -> T::Styled {
        let mut x = x.stylize();
        let styled = x.as_mut();
        styled.foreground_color = self.fg;
        styled.background_color = self.bg;
        if self.bold {
            styled.attributes.set(Attribute::Bold);
        }
        if self.dimmed {
            styled.attributes.set(Attribute::Dim);
        }
        if self.italic {
            styled.attributes.set(Attribute::Italic);
        }
        if self.striked {
            styled.attributes.set(Attribute::CrossedOut);
        }
        if self.underlined {
            styled.attributes.set(Attribute::Underlined);
        }
        return x;
    }
}

pub struct Theme {
    pub line_number: CharDisplay
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            line_number: CharDisplay {
                fg: Some(Color::Magenta),
                bg: None,
                bold: false,
                dimmed: false,
                italic: false,
                striked: false,
                underlined: false,
            }
        }
    }
}
