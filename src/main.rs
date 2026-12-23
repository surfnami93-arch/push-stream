use semver::Version;
use std::env;
#[allow(unused_imports)]
use std::fs;
use std::io::Error;
use std::io::ErrorKind;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

fn main() -> Result<(), semver::Error> {
    let cmds = env::args().collect::<Vec<String>>();
    let path = dir();
    // cargo
    /*
    let r = input("Please enter the version (Press Enter to auto-fill): ");
    let manifest_path = path.join("Cargo.toml");
    let content = fs::read_to_string(&manifest_path);
    let mut after_text = String::new();
    let mut is_package = false;
    let owned = String::new();
    for line in content.unwrap().lines() {
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();

        let out: String = if compact == "[package]" {
            is_package = true;
            line.to_string()
        } else if compact.starts_with('[') {
            is_package = false; // 別のセクションに入ったら終了
            line.to_string()
        } else if is_package && compact.starts_with("version=") {
            if r.trim().is_empty() {
                // タグが無い場合: Cargo.toml の version を上げる
                let (_, after) = line.split_once('=').unwrap();
                let mut v = Version::parse(after.trim().trim_matches('"'))?;
                v.patch += 1;
                format!("version = \"{}\"", v)
            } else {
                // タグがある場合: r をそのまま使う
                format!("version = \"{}\"", r)
            }
        } else {
            line.to_string()
        };

        after_text.push_str(&out);
        after_text.push('\n');
    }
    std::fs::write(&manifest_path, after_text).unwrap();
    let cargo_path = search_command("cargo").expect("Error: unknown cargo command");
    println!("Building...");
    excuting_exe(
        &cargo_path,
        vec![
            "build".to_string(),
            "--release".to_string(),
            "--manifest-path".to_string(),
            manifest_path.display().to_string().clone(),
        ],
    );
    */
    // git base
    let git_path = search_command("git").unwrap();
    let mut vt = false;
    let mut re = false;
    for com in cmds {
        match com.as_str() {
            "-v" => vt = true,
            "-r" => {
                re = true;
                vt = true
            }
            _ => {}
        }
    }
    // if commit
    if path.join(".git").exists() {
        if re {
            is_login();
        }
        // GitHub Push
        let mut ver = String::new();
        if vt {
            ver = input(
                "Please enter the version when committing to GitHub (Press Enter to auto-fill): ",
            );
        }
        let mut version: String;
        // input() は既に trim 済みなので、空かどうかだけを見れば足りる
        if ver.is_empty() && vt {
            version = next_version();
        } else {
            version = ver.clone();
        }
        let mut com = input("Enter a comment for your GitHub commit: ");
        if com.trim().is_empty() && vt {
            com = format!("release {}", version);
        }
        excuting_exe(&git_path, vec!["add".to_string(), ".".to_string()]);
        excuting_exe(&git_path, vec!["commit".to_string(), "-m".to_string(), com]);
        if vt {
            excuting_exe(
                &git_path,
                vec![
                    "tag".to_string(),
                    "-a".to_string(),
                    version.clone(),
                    "-m".to_string(),
                    version.clone(),
                ],
            );
        }

        excuting_exe(
            &git_path,
            vec![
                "push".to_string(),
                if vt {
                    "--follow-tags".to_string()
                } else {
                    String::new()
                },
            ],
        );
        if re {
            let is_release = match input("Please select either R (Release) or L (Latest) (Pressing Enter will select Latest): ").trim().to_lowercase().as_str() {
                "r" => true,
                _ => false,
            };
            if version.is_empty() {
                version = input(
                    "Please specify the version to include when pushing (If only “Enter” is used, it will match the tag version.): ",
                );
            }
            if ver.is_empty() && vt {
                version = get_version();
            }
            // タイトルとノートの設定
            let mut title = input("Please enter a title (press Enter to auto-fill): ");
            let note = input("Please enter your notes: ");

            if is_release {
                if title.is_empty() {
                    title = format!("Release {}", version);
                }
                excute_gh(vec![
                    "release",
                    "create",
                    version.as_str(),
                    "--title",
                    title.as_str(),
                    "--notes",
                    note.as_str(),
                    "--latest=false",
                ]); // リリースの処理
            } else {
                if title.is_empty() {
                    title = format!("Latest {}", version);
                }
                excute_gh(vec![
                    "release",
                    "create",
                    format!("{}-beta", version).as_str(),
                    "--title",
                    title.as_str(),
                    "--notes",
                    note.as_str(),
                ]); // ラテストの処理
            }
        }
    } else {
        if re {
            is_login();
        }
        let link = input(
            "・Set up a remote repository
After setting up a repository on GitHub, please enter the link
https://github.com/
link: ",
        );
        // loop or version = owned;

        // version = owned;
        let mut version = String::new();
        if vt {
            version = input(
                "Please enter the version when committing to GitHub(If the input is empty, the value will be 0.1.0): ",
            );
        }
        let gitignore = input(
            "Please select a .gitignore template (or enter your own if you're writing it from scratch).
( Rust, Python, Node.js, TypeScript, Go, Java, Kotlin, C, C++, C#, .NET, Swift, iOS, PHP, Ruby, Rails)
select: "
        );
        let content = select_gitignore(gitignore.as_str());
        let content = content.as_str();
        fs::write(path.join(".gitignore"), content).unwrap();
        if version.trim().is_empty() && vt {
            version = "0.1.0".to_string();
        }
        excuting_exe(&git_path, vec!["init".to_string()]);
        excuting_exe(&git_path, vec!["add".to_string(), ".".to_string()]);
        excuting_exe(
            &git_path,
            vec![
                "commit".to_string(),
                "-m".to_string(),
                "Initial commit".to_string(),
            ],
        );
        if vt {
            excuting_exe(
                &git_path,
                vec![
                    "tag".to_string(),
                    "-a".to_string(),
                    version.clone(),
                    "-m".to_string(),
                    version.clone(),
                ],
            );
        }
        excuting_exe(
            &git_path,
            vec![
                "remote".to_string(),
                "add".to_string(),
                "origin".to_string(),
                link,
            ],
        );
        excuting_exe(
            &git_path,
            vec!["branch".to_string(), "-M".to_string(), "main".to_string()],
        );
        excuting_exe(&git_path, vec!["fetch".to_string(), "origin".to_string()]);
        excuting_exe(
            &git_path,
            vec![
                "push".to_string(),
                "-u".to_string(),
                "origin".to_string(),
                "main".to_string(),
                if vt {
                    "--follow-tags".to_string()
                } else {
                    String::new()
                },
                "--force-with-lease".to_string(),
            ],
        );
        excuting_exe(
            &git_path,
            vec!["push".to_string(), "origin".to_string(), version.clone()],
        );
        if re {
            let is_release = match input("Please select either R (Release) or L (Latest) (Pressing Enter will select Latest): ").trim().to_lowercase().as_str() {
                "r" => true,
                _ => false,
            };
            if version.is_empty() {
                version = input(
                    "Please specify the version to include when pushing (If only “Enter” is used, it will match the tag version.): ",
                );
            }
            if version.is_empty() {
                version = get_version();
            }
            if version.is_empty() {
                version = "0.1.0".to_string();
            }
            // タイトルとノートの設定
            let mut title = input("Please enter a title (press Enter to auto-fill): ");
            let note = input("Please enter your notes: ");

            if is_release {
                if title.is_empty() {
                    title = format!("Release {}", version);
                }
                excute_gh(vec![
                    "release",
                    "create",
                    version.as_str(),
                    "--title",
                    title.as_str(),
                    "--notes",
                    note.as_str(),
                    "--latest=false",
                ]); // リリースの処理
            } else {
                if title.is_empty() {
                    title = format!("Latest {}", version);
                }
                excute_gh(vec![
                    "release",
                    "create",
                    format!("{}-beta", version).as_str(),
                    "--title",
                    title.as_str(),
                    "--notes",
                    note.as_str(),
                ]); // ラテストの処理
            }
        }
    }
    Ok(())
}

fn input(value: &str) -> String {
    let mut input = String::new();

    print!("{}", value);
    io::stdout().flush().unwrap(); // ← これを追加

    io::stdin().read_line(&mut input).expect("入力エラー");

    input.trim().to_string()
}

fn dir() -> PathBuf {
    match env::current_dir() {
        Ok(path) => path,                             // 成功: PathBuf を取り出して返す
        Err(e) => panic!("current_dir error: {}", e), // 失敗: panic
    }
}
fn excuting_exe(path: &std::path::Path, arguments: Vec<String>) {
    Command::new(path)
        .args(arguments)
        .status()
        .expect("起動できませんでした");
}
fn search_command(cmd_name: &str) -> std::io::Result<std::path::PathBuf> {
    let path = std::env::var("PATH")
        .unwrap_or_default()
        .split(';')
        .find_map(|dir| {
            let candidate = std::path::Path::new(dir)
                .join(cmd_name)
                .with_extension("exe");
            candidate.exists().then_some(candidate)
        });

    match path {
        Some(p) => {
            return Ok(p);
        }
        None => println!("cargo not install"),
    }
    return Err(Error::new(
        ErrorKind::NotFound,
        "Please install Cargo.
            Since Rust Native is built on Cargo, it won't work without Cargo."
            .to_string(),
    ));
}

fn select_gitignore(select: &str) -> String {
    format!(
        "{}\nstatus.txt",
        match select {
            "Rust" => {
                "/target/
**/*.rs.bk"
            }
            "Python" => {
                "__pycache__/
*.py[cod]
.venv/
venv/
env/
*.egg-info/
dist/
build/
.pytest_cache/
.ipynb_checkpoints/
.env"
            }
            "Node.js" | "Next.js" => {
                "node_modules/
dist/
build/
.env
.env.local
npm-debug.log*
yarn-error.log*
*.tsbuildinfo
.next/
.nuxt/
coverage/"
            }
            "Go" => {
                "/bin/
*.exe
*.test
*.out
vendor/
go.work
.env"
            }
            "Java" | "Kotlin" => {
                "*.class
*.jar
*.war
target/
build/
.gradle/
out/
.idea/
*.iml
hs_err_pid*"
            }
            "C" | "C++" => {
                "*.o
*.obj
*.a
*.lib
*.so
*.dll
*.exe
*.out
build/
cmake-build-*/
CMakeCache.txt
CMakeFiles/
compile_commands.json"
            }
            "C#" | ".NET" => {
                "bin/
obj/
*.user
*.suo
.vs/
*.nupkg
packages/
TestResults/"
            }
            "Swift" | "iOS" => {
                ".DS_Store
build/
DerivedData/
*.xcuserstate
xcuserdata/
.build/
Pods/
*.ipa
*.dSYM.zip"
            }
            "PHP" => {
                "/vendor/
.env
composer.phar
*.log
/storage/*.key
.phpunit.result.cache"
            }
            "Ruby" | "Rails" => {
                "*.gem
.bundle/
vendor/bundle/
log/
tmp/
.env
/public/assets
/node_modules/
coverage/"
            }
            _ => select,
        }
    )
}

fn excute_gh(com: Vec<&str>) {
    let gh_path = match search_command("gh") {
        Err(_) => {
            panic!("command: gh(GitHub Cli) install github cli: https://cli.github.com/");
        }
        Ok(a) => a,
    };
    let com = com.iter().map(|s| s.to_string()).collect();
    excuting_exe(gh_path.as_path(), com);
}

fn is_login() {
    if !is_login_file() {
        println!("GitHub CLI auth");
        println!(
            "After copying a code like AF0F-81CA, press Enter, then enter that code on GitHub to connect."
        );
        println!("Please follow the instructions on the website.");
        excute_gh(vec![
            "auth",
            "setup-git",
            "--hostname",
            "github.com",
            "--force",
        ]);
        excute_gh(vec!["auth", "login", "-c", "-p", "https", "-w"]);
        fs::File::create(dir().join("status.txt")).unwrap();
    }
}

fn is_login_file() -> bool {
    dir().join("status.txt").exists()
}
fn next_version() -> String {
    let git_path = search_command("git").unwrap();
    let version: String;
    let output = Command::new(&git_path)
        .arg("tag")
        .arg("--sort=-version:refname")
        .output()
        .expect("tag取得中にエラーが発生しました");
    // git tag は全タグを改行区切りで返す(新しい順)。
    // バージョンとして読める最初のタグ(= 最新)を探す。
    let stdout = String::from_utf8_lossy(&output.stdout);
    let latest = stdout
        .lines()
        .map(|l| l.trim().trim_start_matches('v'))
        .find_map(|l| Version::parse(l).ok());

    match latest {
        Some(mut v) => {
            v.patch += 1;
            version = v.to_string();
        }
        None => {
            println!("Since the tag didn't include a version number, I'm setting it to 0.1.0");
            version = "0.1.0".to_string();
        }
    }
    version
}

fn get_version() -> String {
    let git_path = search_command("git").unwrap();
    let output = Command::new(&git_path)
        .arg("tag")
        .arg("--sort=-version:refname")
        .output()
        .expect("tag取得中にエラーが発生しました");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let latest = stdout
        .lines()
        .map(|l| l.trim().trim_start_matches('v'))
        .find_map(|l| Version::parse(l).ok());
    match latest {
        Some(v) => v.to_string(),
        None => {
            println!("Since the tag didn't include a version number, I'm setting it to 0.1.0");
            "0.1.0".to_string()
        }
    }
}
