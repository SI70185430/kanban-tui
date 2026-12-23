use std::env;
use std::error::Error;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, IsTerminal, Write};
use std::path::{Path, PathBuf};

use clap::{Arg, Command, value_parser};
use kanban_tui::store::Store;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub(super) fn run() -> Result<()> {
    let mut matches = Command::new("kb")
        .version(env!("CARGO_PKG_VERSION"))
        .about("projectごとのカンバンボードを端末で操作します。")
        .after_help(
            "初回は保存先を表示し、端末で y を入力した場合だけ作成します。\n\
             パイプ入力・出力リダイレクトからは新規作成しません。\n\
             既存ボードのGit除外設定やGit indexは変更しません。\n\
             通常起動は端末が必要です。タスクの作成・編集・削除・移動・並べ替え・優先度設定に対応しています。",
        )
        .arg(
            Arg::new("project")
                .long("project")
                .value_name("path")
                .value_parser(value_parser!(PathBuf))
                .help("対象project（省略時は作業ディレクトリ、親は探索しません）"),
        )
        .arg(
            Arg::new("licenses")
                .long("licenses")
                .action(clap::ArgAction::SetTrue)
                .help("本体の MIT ライセンスを表示します"),
        )
        .get_matches();

    if matches.get_flag("licenses") {
        let mut out = io::stdout().lock();
        out.write_all(include_bytes!("../LICENSE"))?;
        out.flush()?;
        return Ok(());
    }

    let project = matches.remove_one::<PathBuf>("project");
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
        return Err("TUIの起動にはstdin・stdoutともに通常の端末が必要です".into());
    }
    // Keep the Store (and its board-use lock) alive until the TUI exits.
    crate::tui::run(&project, board, &mut store)?;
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
