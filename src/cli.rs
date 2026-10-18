use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use kanban_tui::store::Store;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(super) fn run() -> Result<()> {
    let mut project = None;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!(
                    "使い方: kanban_tui [--project <path>]\n\
                     \n\
                     --project <path>  対象project（省略時は作業ディレクトリ、親は探索しません）\n\
                     -h, --help        このヘルプを表示\n\
                     \n\
                     初回は保存先を表示し、端末で y を入力した場合だけ作成します。\n\
                     パイプ入力・出力リダイレクトからは新規作成しません。\n\
                     既存ボードのGit除外設定やGit indexは変更しません。\n\
                     通常起動は端末が必要です。現在のTUIは表示・選択のみ対応しています。"
                );
                return Ok(());
            }
            Some("--project") if project.is_none() => {
                let path = args
                    .next()
                    .ok_or("--project の後にpathを指定してください")?;
                if path.is_empty() || path.as_encoded_bytes().starts_with(b"-") {
                    return Err("--project の後にpathを指定してください（-で始まる相対pathには ./ を付けてください）".into());
                }
                project = Some(PathBuf::from(path));
            }
            _ => {
                return Err(format!(
                    "未対応または重複した引数です: {}（--help を参照）",
                    arg.display()
                )
                .into());
            }
        }
    }

    let project = project.map_or_else(env::current_dir, Ok)?.canonicalize()?;
    if !project.is_dir() {
        return Err("projectには既存のディレクトリを指定してください".into());
    }
    let directory = project.join(".kanban-tui");
    let database = directory.join("board.sqlite3");
    println!("保存先: {}", database.display());

    // Only NotFound offers creation. Every other failure is returned, and an
    // existing entry (including an invalid DB) always takes the non-CREATE path.
    let mut store = match fs::symlink_metadata(&database) {
        Ok(_) => Store::open(&project)?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
                return Err("ボードがありません。初回作成は通常の端末で起動し、表示された保存先を確認してください".into());
            }
            print!("この保存先に新しいボードを作成しますか？ [y/N]: ");
            io::stdout().flush()?;
            let mut answer = String::new();
            io::stdin().lock().read_line(&mut answer)?;
            if !answer.trim().eq_ignore_ascii_case("y") {
                println!("作成を取り消しました。");
                return Ok(());
            }
            let store = Store::create(&project)?;
            create_ignore(&directory)?;
            store
        }
        Err(error) => return Err(error.into()),
    };
    let board = store.load()?;
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("TUIの起動にはstdin・stdoutともに通常の端末が必要です（--help を参照）".into());
    }
    // Keep the Store (and its board-use lock) alive until the TUI exits.
    crate::tui::run(&project, &board)?;
    drop(store);
    Ok(())
}

fn create_ignore(directory: &Path) -> Result<()> {
    match OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join(".gitignore"))
    {
        Ok(mut file) => {
            file.write_all(b"*\n")?;
            file.sync_all()?;
            File::open(directory)?.sync_all()?;
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            eprintln!(
                "既存の .kanban-tui/.gitignore は変更していません。Git除外を確認してください。"
            );
        }
        Err(error) => return Err(error.into()),
    }
    // Ignore rules cannot remove files already tracked by Git. Never edit the
    // user's root ignore file or index, even after confirmed board creation.
    println!("既にGitで追跡中のファイルは除外されません。Git indexは変更していません。");
    Ok(())
}
