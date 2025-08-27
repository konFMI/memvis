use std::io::{stdout, Write};

pub fn println_aligned(args: std::fmt::Arguments) -> std::io::Result<()> {
    let mut out = stdout();
    write!(out, "\r{}\n", args)?;
    out.flush()
}

pub fn println_aligned_str(text: &str) -> std::io::Result<()> {
    println_aligned(format_args!("{}", text))
}