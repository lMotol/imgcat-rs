use base64::{Engine as _, engine::general_purpose};
use image::io::Reader as ImageReader;
use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);
    let img = ImageReader::open(args[1].clone())?.decode()?;
    println!(
        "w: {}, h: {}, color: {:?}",
        img.width(),
        img.height(),
        img.color()
    );

    use std::io::IsTerminal;
    println!("tty={}", std::io::stdout().is_terminal());

    let path = Path::new("../materials/img/riza-don.jpg");
    print_img(path)?;

    Ok(())
}

fn print_img(path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    // TODO: imgcat に習って 200 byte ごとに分割出力に対応する
    let path = path.as_ref();
    let bytes = fs::read(path)?;
    let b64_data = general_purpose::STANDARD.encode(&bytes);
    let b64_name = general_purpose::STANDARD.encode(path.to_string_lossy().as_bytes());
    let size = bytes.len();
    eprintln!("read {} bytes", bytes.len());
    let mut out = io::stdout().lock();
    let is_tmux = std::env::var("TERM")
        .map(|t| t.starts_with("tmux") || t.starts_with("screen"))
        .unwrap_or(false);

    if is_tmux {
        write!(out, "\x1bPtmux;\x1b\x1b]")?;
    } else {
        write!(out, "\x1b]")?;
    }
    let payload = format!(
        "1337;File=inline=1;name={};size={}:{}",
        b64_name, size, b64_data
    );
    if is_tmux {
        out.write_all(payload.as_bytes())?;
        write!(out, "\x07\x1b\\")?;
    } else {
        out.write_all(payload.as_bytes())?;
        write!(out, "\x07")?;
    }
    writeln!(out)?;
    out.flush()?;

    Ok(())
}
