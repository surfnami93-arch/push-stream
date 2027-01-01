use semver::Version;
use std::env;
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, Stdio};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() {
    if let Err(e) = run() {
        eprintln!("エラー: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let mut vt = false; // -v: タグを付ける
    let mut re = false; // -r: GitHub Release を作る（-v も有効になる）
    let args = env::args().collect::<Vec<String>>();
    for arg in args.iter().map(|s| s.as_str()).skip(1) {
        match arg {
            "-help" => {
                println!(
                    "-help   Displays help
-v      Add a version tag.
-r      Add it to a release using the GitHub CLI."
                );
                std::process::exit(0);
            }
            "-v" | "-V" => vt = true,
            "-r" | "-R" => {
                re = true;
                vt = true;
            }
            other => return Err(format!("不明なオプションです: {other}").into()),
        }
    }

    if re {
        login()?;
    }

    let version = if Path::new(".git").exists() {
        update_repo(vt)?
    } else {
        new_repo(vt)?
    };

    if re {
        if let Some(version) = version {
            release(&version)?;
        }
    }
    Ok(())
}

/// 既存リポジトリ: commit → tag → push
fn update_repo(vt: bool) -> Result<Option<String>> {
    if !succeeds("git", &["symbolic-ref", "-q", "HEAD"])? {
        return Err("detached HEAD です。`git switch main` などでブランチに戻ってください".into());
    }
    if succeeds("git", &["rev-parse", "-q", "--verify", "MERGE_HEAD"])? {
        return Err("マージが途中です。完了するか `git merge --abort` してください".into());
    }

    if vt {
        exec("git", &["fetch", "origin", "--tags"])?;
    }

    let version = if vt {
        let v = input(
            "Please enter the version when committing to GitHub (Press Enter to auto-fill): ",
        )?;
        let v = if v.is_empty() { next_version()? } else { v };
        let tag_ref = format!("refs/tags/{v}");
        if succeeds("git", &["rev-parse", "-q", "--verify", &tag_ref])? {
            return Err(format!("タグ {v} はすでに存在します").into());
        }
        Some(v)
    } else {
        None
    };

    let mut comment = input("Enter a comment for your GitHub commit: ")?;
    if comment.is_empty() {
        comment = match &version {
            Some(v) => format!("release {v}"),
            None => "update".to_string(),
        };
    }

    exec("git", &["add", "."])?;
    commit_if_changed(&comment)?;
    sync_with_remote()?;

    if let Some(v) = &version {
        exec("git", &["tag", "-a", v, "-m", v])?;
    }
    // 拒否された場合はここで止まる（force push はしない）
    exec("git", &["push", "-u", "origin", "HEAD"])?;
    if let Some(v) = &version {
        exec("git", &["push", "origin", v])?;
    }
    Ok(version)
}

/// 新規リポジトリ: init → commit → (GitHub側を取り込む) → tag → push
fn new_repo(vt: bool) -> Result<Option<String>> {
    let link = input(
        "・Set up a remote repository
After setting up a repository on GitHub, please enter the link
https://github.com/
link: ",
    )?;
    if link.is_empty() {
        return Err("リンクが入力されていません".into());
    }
    let url = if link.starts_with("https://") || link.starts_with("git@") {
        link
    } else {
        format!("https://github.com/{link}")
    };

    let version = if vt {
        let v = input("Please enter the version when committing to GitHub (If empty, 0.1.0): ")?;
        Some(if v.is_empty() { "0.1.0".to_string() } else { v })
    } else {
        None
    };

    // 既存の .gitignore は上書きしない
    if !Path::new(".gitignore").exists() {
        let select = input(
            "Please select a .gitignore template (or enter your own).
( Rust, Python, Node.js, TypeScript, Go, Java, Kotlin, C, C++, C#, .NET, Swift, iOS, PHP, Ruby, Rails)
select: ",
        )?;
        fs::write(".gitignore", format!("{}\n", select_gitignore(&select)))?;
    }

    exec("git", &["init"])?;
    exec("git", &["add", "."])?;
    commit_if_changed("Initial commit")?;
    exec("git", &["branch", "-M", "main"])?;
    exec("git", &["remote", "add", "origin", &url])?;

    // GitHubに main があれば先に取り込む
    sync_with_remote()?;

    if let Some(v) = &version {
        exec("git", &["tag", "-a", v, "-m", v])?;
    }
    exec("git", &["push", "-u", "origin", "main"])?;
    if let Some(v) = &version {
        exec("git", &["push", "origin", v])?;
    }
    Ok(version)
}

/// R: Latestにしない / L(Enter): Latestにする
fn release(version: &str) -> Result<()> {
    let kind = input("Please select either R (Release) or L (Latest) (Enter = Latest): ")?;
    let is_release = kind.eq_ignore_ascii_case("r");

    let mut title = input("Please enter a title (press Enter to auto-fill): ")?;
    if title.is_empty() {
        let label = if is_release { "Release" } else { "Latest" };
        title = format!("{label} {version}");
    }
    let note = input("Please enter your notes: ")?;
    let latest = if is_release {
        "--latest=false"
    } else {
        "--latest"
    };

    exec(
        "gh",
        &[
            "release",
            "create",
            version,
            "--verify-tag",
            "--title",
            &title,
            "--notes",
            &note,
            latest,
        ],
    )
}

fn login() -> Result<()> {
    if succeeds("gh", &["auth", "status", "--hostname", "github.com"])? {
        return Ok(());
    }
    println!("GitHub CLI auth");
    exec(
        "gh",
        &[
            "auth",
            "login",
            "-h",
            "github.com",
            "-p",
            "https",
            "-w",
            "-c",
        ],
    )?;
    exec("gh", &["auth", "setup-git", "--hostname", "github.com"])
}

fn input(message: &str) -> Result<String> {
    print!("{message}");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_string())
}

/// コマンドを実行し、失敗したらエラーにする
fn exec(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| format!("{program} を起動できません: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("失敗しました: {program} {}", args.join(" ")).into())
    }
}

/// 確認用: 出力を表示せず、成功かどうかだけ返す
fn succeeds(program: &str, args: &[&str]) -> Result<bool> {
    let status = Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("{program} を起動できません: {e}"))?;
    Ok(status.success())
}

fn commit_if_changed(message: &str) -> Result<()> {
    if succeeds("git", &["diff", "--cached", "--quiet"])? {
        println!("コミットする変更はありません");
        Ok(())
    } else {
        exec("git", &["commit", "-m", message])
    }
}

/// 一番大きいバージョンのタグのパッチ番号を1つ上げる
fn next_version() -> Result<String> {
    let output = Command::new("git").arg("tag").output()?;
    if !output.status.success() {
        return Err("タグを取得できませんでした".into());
    }
    let latest = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|l| Version::parse(l.trim().trim_start_matches('v')).ok())
        .max();

    Ok(match latest {
        Some(v) => Version::new(v.major, v.minor, v.patch + 1).to_string(),
        None => "0.1.0".to_string(),
    })
}

fn select_gitignore(select: &str) -> &str {
    match select {
        "Rust" => "/target/\n**/*.rs.bk",
        "Python" => {
            "__pycache__/\n*.py[cod]\n.venv/\nvenv/\nenv/\n*.egg-info/\ndist/\nbuild/\n.pytest_cache/\n.ipynb_checkpoints/\n.env"
        }
        "Node.js" | "Next.js" | "TypeScript" => {
            "node_modules/\ndist/\nbuild/\n.env\n.env.local\nnpm-debug.log*\nyarn-error.log*\n*.tsbuildinfo\n.next/\n.nuxt/\ncoverage/"
        }
        "Go" => "/bin/\n*.exe\n*.test\n*.out\nvendor/\ngo.work\n.env",
        "Java" | "Kotlin" => {
            "*.class\n*.jar\n*.war\ntarget/\nbuild/\n.gradle/\nout/\n.idea/\n*.iml\nhs_err_pid*"
        }
        "C" | "C++" => {
            "*.o\n*.obj\n*.a\n*.lib\n*.so\n*.dll\n*.exe\n*.out\nbuild/\ncmake-build-*/\nCMakeCache.txt\nCMakeFiles/\ncompile_commands.json"
        }
        "C#" | ".NET" => "bin/\nobj/\n*.user\n*.suo\n.vs/\n*.nupkg\npackages/\nTestResults/",
        "Swift" | "iOS" => {
            ".DS_Store\nbuild/\nDerivedData/\n*.xcuserstate\nxcuserdata/\n.build/\nPods/\n*.ipa\n*.dSYM.zip"
        }
        "PHP" => "/vendor/\n.env\ncomposer.phar\n*.log\n/storage/*.key\n.phpunit.result.cache",
        "Ruby" | "Rails" => {
            "*.gem\n.bundle/\nvendor/bundle/\nlog/\ntmp/\n.env\n/public/assets\n/node_modules/\ncoverage/"
        }
        _ => select,
    }
}

/// 今いるブランチ名を取得する
fn current_branch() -> Result<String> {
    let output = Command::new("git")
        .args(["symbolic-ref", "--short", "HEAD"])
        .output()?;
    if !output.status.success() {
        return Err("ブランチ名を取得できませんでした".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// リモートに同名ブランチがあれば、そのコミットを取り込む
fn sync_with_remote() -> Result<()> {
    let branch = current_branch()?;
    let branch_ref = format!("refs/heads/{branch}");
    if !succeeds(
        "git",
        &["ls-remote", "--exit-code", "--heads", "origin", &branch_ref],
    )? {
        return Ok(()); // 初回pushなど
    }

    if let Err(e) = exec("git", &["pull", "--rebase=merges", "origin", &branch]) {
        // 途中状態を残さない（ローカルのコミットは残る）
        succeeds("git", &["rebase", "--abort"])?;
        return Err(format!(
            "{e}\nリモートの取り込みに失敗しました。競合した場合は `git pull --rebase origin {branch}` を実行して手動で解決してください"
        )
        .into());
    }
    Ok(())
}
