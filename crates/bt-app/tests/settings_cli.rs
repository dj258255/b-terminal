//! #1080: `kkaebi +settings-schema`·`+set-config`를 실제 실행 파일로 돌린다. 창은 뜨지 않는다.
//! 사용자의 진짜 설정은 읽지도 쓰지도 않게 HOME과 XDG_CONFIG_HOME을 임시 폴더로 바꾼다
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bt-settings-cli-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(home: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kkaebi"))
        .args(args)
        .env_clear()
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join(".config"))
        .output()
        .unwrap()
}

fn schema(home: &Path) -> serde_json::Value {
    let o = run(home, &["+settings-schema"]);
    assert_eq!(o.status.code(), Some(0), "{}", String::from_utf8_lossy(&o.stderr));
    serde_json::from_slice(&o.stdout).unwrap()
}

#[test]
fn config_path_follows_the_loader_with_new_and_old_names() {
    let home = tmp("path");
    let xdg = home.join(".config");
    // 아무것도 없으면 새 이름
    assert_eq!(
        schema(&home)["config_path"],
        xdg.join("kkaebi/config").to_string_lossy().as_ref()
    );
    // 옛 파일만 있으면 옛 경로
    std::fs::create_dir_all(xdg.join("b-terminal")).unwrap();
    std::fs::write(xdg.join("b-terminal/config"), "font-size = 17\n").unwrap();
    let v = schema(&home);
    assert_eq!(
        v["config_path"],
        xdg.join("b-terminal/config").to_string_lossy().as_ref()
    );
    let size = &v["groups"][0]["items"][1];
    assert_eq!(
        (size["key"].as_str(), size["value"].as_str(), size["set"].as_bool()),
        (Some("font-size"), Some("17"), Some(true))
    );
    // 새 파일이 생기면 새 경로
    std::fs::create_dir_all(xdg.join("kkaebi")).unwrap();
    std::fs::write(xdg.join("kkaebi/config"), "").unwrap();
    assert_eq!(
        schema(&home)["config_path"],
        xdg.join("kkaebi/config").to_string_lossy().as_ref()
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn set_config_edits_the_file_the_schema_reports() {
    let home = tmp("set");
    let path = PathBuf::from(schema(&home)["config_path"].as_str().unwrap());
    let o = run(&home, &["+set-config", "cursor-style", "bar"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(o.stdout.is_empty() && o.stderr.is_empty());
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .ends_with("cursor-style = bar\n")
    );
    let v = schema(&home);
    let item = v["groups"][2]["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["key"] == "cursor-style")
        .unwrap()
        .clone();
    assert_eq!(
        (item["value"].as_str(), item["set"].as_bool()),
        (Some("bar"), Some(true))
    );
    // 틀린 값: 종료 1, 표준 오류 한 줄, 파일 그대로
    let before = std::fs::read_to_string(&path).unwrap();
    let o = run(&home, &["+set-config", "cursor-style", "triangle"]);
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(String::from_utf8_lossy(&o.stderr).lines().count(), 1);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), before);
    // 초기화
    let o = run(&home, &["+set-config", "--reset", "cursor-style"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(!std::fs::read_to_string(&path).unwrap().contains("cursor-style"));
    let _ = std::fs::remove_dir_all(&home);
}
