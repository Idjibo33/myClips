use myclips::ui;

use myclips::store::{data_path, Result, Store, MAX_INPUT};
use std::io::Read;

fn command(args: &[String]) -> Result<()> {
    let mut store = Store::open(&data_path()?)?;
    match args {
        [cmd, mime] if cmd == "ingest" => {
            let mut data = Vec::new();
            std::io::stdin()
                .take(MAX_INPUT as u64 + 1)
                .read_to_end(&mut data)?;
            println!("{}", serde_json::to_string(&store.capture(mime, &data)?)?);
        }
        [cmd] if cmd == "bridge" => println!("{}", serde_json::to_string(&store.bridge()?)?),
        [cmd, token] if cmd == "ack" => {
            store.ack_restore(token.parse()?)?;
            println!("null");
        }
        [cmd] if cmd == "toggle-pause" => {
            store.toggle_pause()?;
            println!("null");
        }
        [cmd] if cmd == "status" => println!("{}", serde_json::to_string(&store.stats()?)?),
        _ => {
            return Err(
                "Usage : myclips [ingest MIME | bridge | ack TOKEN | toggle-pause | status]".into(),
            )
        }
    }
    Ok(())
}

fn main() -> gtk::glib::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        ui::run()
    } else if let Err(error) = command(&args) {
        eprintln!("MyClips : {error}");
        gtk::glib::ExitCode::FAILURE
    } else {
        gtk::glib::ExitCode::SUCCESS
    }
}
