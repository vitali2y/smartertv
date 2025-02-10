// export PROCEED_SCRIPT=./scripts/proceed_file.sh; mold -run cargo r \
//   --release --example watch_and_build -- ./cordova/assets .

use notify::{
    event::{AccessKind::Close, AccessMode::Write},
    Config,
    EventKind::Access,
    RecommendedWatcher, RecursiveMode, Watcher,
};
use std::{
    env,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

fn main() -> Result<(), failure::Error> {
    let script = env::var("PROCEED_SCRIPT").expect("PROCEED_SCRIPT env var is not set!");

    let args: Vec<String> = env::args().collect();
    match args.len() {
        1 => println!("Usage:\n\texport PROCEED_SCRIPT=./scripts/proceed_file.sh;\n\t./bin/watch_and_build <target_dir1> [<target_dir2>] ..."),
        _ => {
            watch_and_build(script, args[1..].iter().map(|x| x.to_string()).collect::<Vec<_>>())?;
        }
    }
    Ok(())
}

fn watch_and_build(script: String, targets: Vec<String>) -> notify::Result<()> {
    // TODO: notify_debouncer_mini
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(tx, Config::default())?;
    let curr_dir = env::current_dir()?.into_os_string().into_string();

    for target in targets.iter() {
        watcher.watch(
            Path::new(&format!("{}/{target}", curr_dir.clone().unwrap())),
            RecursiveMode::Recursive,
        )?;
    }

    for res in rx {
        match res {
            Ok(event) => {
                if event.kind == Access(Close(Write)) {
                    let p = <PathBuf as Clone>::clone(&event.paths.clone()[0])
                        .into_os_string()
                        .into_string()
                        .unwrap();
                    // TODO: "--ignored /target/ --ignored /www/" CLI arg for path pattern
                    if !(p.contains("/target/") || p.contains("/www/") || p.contains("/platforms/"))
                    {
                        match Command::new(script.clone())
                            .arg(p)
                            .stdout(Stdio::piped())
                            .spawn()
                        {
                            Ok(child) => match child.wait_with_output() {
                                Ok(status) => {
                                    println!("{:?}", String::from_utf8(status.stdout).unwrap())
                                }
                                Err(err) => {
                                    println!("failed to run: {err}");
                                }
                            },
                            Err(err) => {
                                println!("failed to run: {err}");
                            }
                        }
                    }
                }
            }
            Err(error) => println!("error: {error:?}"),
        }
    }

    Ok(())
}
