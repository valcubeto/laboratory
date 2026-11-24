const LONG_ABOUT: &str = r#"
This is a long help message
"#;

#[derive(clap::Parser)]
#[command(version, about, long_about = LONG_ABOUT.trim())]
pub struct ParsedArgs {

}
