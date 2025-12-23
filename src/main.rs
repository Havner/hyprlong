use rustix::{io, fs, time};

type GenericResult<T> = Result<T, Box<dyn std::error::Error>>;


macro_rules! err {
    ($($arg:tt)+) => (Err(format!($($arg)+)))
}

fn dispatch(params: &str) -> GenericResult<()>
{
    let mut c = std::process::Command::new("hyprctl");
    c.arg("dispatch");
    params.split(" ").for_each(|e| { c.arg(e); });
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
    if params.len() < 1 {
        err!("down mode needs a param: stamp")?;
    }

    let stamp = get_stamp(&params[0])?;
    std::fs::write(stamp, "")?;

    Ok(())
}

fn up(params: &[String]) -> GenericResult<()>
{
    if params.len() < 4 {
        err!("up mode needs 4 params: stamp dispatch_short interval dispatch_long")?;
    }

    let curr = time::clock_gettime(time::ClockId::Realtime);
    let curr_ms = curr.tv_sec * 1_000 + curr.tv_nsec / 1_000_000;

    let stamp = get_stamp(&params[0])?;
    let st = fs::statx(fs::CWD, stamp.as_str(), fs::AtFlags::empty(), fs::StatxFlags::MTIME)
        .map_err(|e| {
            match e {
                io::Errno::NOENT => {
                    println!("stamp file not found, aborting");
                    std::process::exit(0);
                },
                _ => format!("statx: {:?}", e),
            }
        })?;
    let mtime = st.stx_mtime;
    let mtime_ms: i64 = mtime.tv_sec * 1_000 + mtime.tv_nsec as i64 / 1_000_000;
    std::fs::remove_file(stamp)?;

    let diff_ms = curr_ms - mtime_ms;

    let internal_ms = params[2].parse::<i64>()?;
    if diff_ms < internal_ms {
        dispatch(&params[1])?;
    } else {
        dispatch(&params[3])?;
    }

    Ok(())
}

fn main() -> GenericResult<()>
{
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 2 {
        err!("Need a param: mode")?;

    }

    match args[1].as_str() {
        "down" | "press" | "t" => down(&args[2..])?,
        "up" | "release" | "tr" => up(&args[2..])?,
        mode => err!("Wrong mode: {}", mode)?,
    }

    Ok(())
}
