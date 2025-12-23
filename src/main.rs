type GenericResult<T> = Result<T, Box<dyn std::error::Error>>;


macro_rules! err {
    ($($arg:tt)+) => (Err(format!($($arg)+)))
}

fn dispatch(params: &[String]) -> GenericResult<()>
{
    let mut c = std::process::Command::new("hyprctl");
    c.arg("dispatch");
    params.into_iter().for_each(|e| { c.arg(e); });
    println!("{:?}", c);

    let output = c.output()?;
    print!("{}", String::from_utf8(output.stdout)?);
    std::process::exit(output.status.code().unwrap_or(-1));
}

fn get_stamp(name: &str) -> GenericResult<String>
{
    let home = std::env::var("HOME")?;
    let dir = home + "/.cache/hyprlong";
    std::fs::create_dir_all(&dir)?;
    Ok(dir + "/" + name)
}

fn down(params: &[String]) -> GenericResult<()>
{
    let stamp = get_stamp(&params[0])?;
    std::fs::write(stamp, "")?;

    Ok(())
}

fn up(params: &[String]) -> GenericResult<()>
{
    let stamp = get_stamp(&params[0])?;
    match std::fs::metadata(&stamp) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Ok(m) if m.is_file() => {
            std::fs::remove_file(&stamp)?;
            dispatch(&params[1..])?;
        }
        Err(e) => err!("metadata error: {}", e)?,
        Ok(m) => err!("metadata not a file: {:?}", m.file_type())?,
    }

    Ok(())
}

fn main() -> GenericResult<()>
{
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.len() {
        0 => err!("Need at least one param: stamp")?,
        1 => down(&args)?,
        _ => up(&args)?,
    }

    Ok(())
}
