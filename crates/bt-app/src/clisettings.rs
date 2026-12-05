//! 설정 창이 부르는 명령줄 동작 `+settings-schema`, `+set-config`(#1080).
//! 창을 띄우지 않고 JSON을 찍거나 사용자 설정 파일을 고치고 끝난다. 글을 고치는 일은 `bt_core::config_edit`의 순수 함수가
//! 하고, 여기는 파일을 읽고 원자적으로 쓰는 일만 한다

use std::path::{Path, PathBuf};

use bt_core::config_edit;

/// 설정 파일에 적힌 `키 = 값` 줄들(`config-file`로 끌어온 파일 포함, 적힌 차례대로)
fn user_entries(path: &Path) -> Vec<(String, String)> {
    let (mut warnings, mut sources) = (Vec::new(), Vec::new());
    bt_core::config::read_entries(path, 0, &mut warnings, &mut sources)
        .into_iter()
        .map(|e| (e.key, e.value))
        .collect()
}

/// 설치된 고정폭 글꼴 집안 이름(`.`로 시작하는 시스템 숨김 글꼴은 뺌, 이름순, 대소문자 무시, 중복 없음)
fn mono_families(faces: &[bt_render::FaceEntry]) -> Vec<String> {
    let mut v: Vec<String> = faces
        .iter()
        .filter(|f| f.monospaced)
        .map(|f| f.family.clone())
        .collect();
    v.sort_by_key(|f| f.to_lowercase());
    v.dedup();
    v
}

/// 쓸 수 있는 테마 이름: 넣어 둔 것과 사용자 테마 폴더의 파일(이름순, 대소문자 무시, 중복 없음)
fn theme_names(user_dirs: &[PathBuf]) -> Vec<String> {
    let mut v: Vec<String> = bt_core::config::bundled_theme_names().map(str::to_string).collect();
    for d in user_dirs {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') && e.path().is_file() {
                v.push(name);
            }
        }
    }
    v.sort_by_key(|f| f.to_lowercase());
    v.dedup();
    v
}

/// `+settings-schema`가 찍을 JSON 글(한 줄 끝에 줄바꿈)
pub fn schema_text(config_path: &Path, faces: &[bt_render::FaceEntry], theme_dirs: &[PathBuf]) -> String {
    let v = bt_core::settings_schema::schema_json(
        config_path,
        &user_entries(config_path),
        &mono_families(faces),
        &theme_names(theme_dirs),
    );
    format!("{v}\n")
}

/// 글을 같은 폴더의 임시 파일에 쓰고 이름을 바꿔 덮는다(중간에 끊겨도 반쪽 파일이 남지 않게).
/// 원래 파일의 권한을 지키고, 심볼릭 링크면 가리키는 파일을 고친다
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = target.parent().unwrap_or(Path::new("."));
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = dir.join(format!(".{name}.kkaebi-tmp-{}", std::process::id()));
    let result = (|| {
        std::fs::write(&tmp, text)?;
        if let Ok(meta) = std::fs::metadata(&target) {
            std::fs::set_permissions(&tmp, meta.permissions())?;
        }
        std::fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// `+set-config <키> <값>`: 해석기로 검사한 뒤 설정 파일을 고친다. 파일이 없으면 만든다
pub fn set_config(path: &Path, key: &str, value: &str) -> Result<(), String> {
    config_edit::check_value(key, value)?;
    let old = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| format!("설정 폴더를 만들지 못했습니다: {e}"))?;
            }
            crate::cliact::NEW_CONFIG_HEADER.to_string()
        }
        Err(e) => return Err(format!("설정 파일을 읽지 못했습니다: {e}")),
    };
    write_atomic(path, &config_edit::set_key(&old, key, value)).map_err(|e| format!("설정 파일을 쓰지 못했습니다: {e}"))
}

/// `+set-config --reset <키>`: 그 키의 줄을 모두 지운다. 파일이 없거나 그 키가 없으면 아무것도 하지 않는다
pub fn reset_config(path: &Path, key: &str) -> Result<(), String> {
    config_edit::check_text_safe(key, "")?;
    let old = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("설정 파일을 읽지 못했습니다: {e}")),
    };
    let new = config_edit::reset_key(&old, key);
    if new == old {
        return Ok(());
    }
    write_atomic(path, &new).map_err(|e| format!("설정 파일을 쓰지 못했습니다: {e}"))
}

/// 설정 창 목록(`settings_schema::GROUPS`)에 있는 키인가
fn in_schema(key: &str) -> bool {
    bt_core::settings_schema::GROUPS
        .iter()
        .flat_map(|g| g.items)
        .any(|i| i.key == key)
}

/// `+set-config`의 인자를 읽어 실행한다. 실패는 한국어 한 줄
pub fn run_set_config(path: &Path, args: &[String]) -> Result<(), String> {
    // 설정 창에 있는 키만 고친다. keybind·palette처럼 여러 줄이 쌓이는 키를 이 길로 고치면 앞 줄이 사라진다
    if let Some(key) = args.iter().find(|a| !a.starts_with("--")) {
        if !in_schema(key) {
            return Err(format!(
                "설정 창에 있는 키만 이 명령으로 고칩니다(나머지는 설정 파일에서): {key}"
            ));
        }
    }
    match args {
        [flag, key] if flag == "--reset" => reset_config(path, key),
        [key, value] if !key.starts_with("--") => set_config(path, key, value),
        _ => Err("사용법: kkaebi +set-config <키> <값> | kkaebi +set-config --reset <키>".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bt-clisettings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn 파일이_없으면_폴더째_만들고_한_줄을_쓴다() {
        let d = tmpdir("new");
        let p = d.join("kkaebi/config");
        run_set_config(&p, &s(&["font-size", "15"])).unwrap();
        let t = std::fs::read_to_string(&p).unwrap();
        assert!(t.starts_with('#') && t.ends_with("font-size = 15\n"), "{t:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 고친_뒤_다른_줄은_그대로고_해석기가_새_값을_읽는다() {
        let d = tmpdir("edit");
        let p = d.join("config");
        let before = "# 내 설정\n\ntheme = Nord\nfont-size = 12\n# font-size = 99\nkeybind = a=b\n";
        std::fs::write(&p, before).unwrap();
        run_set_config(&p, &s(&["font-size", "16"])).unwrap();
        let after = std::fs::read_to_string(&p).unwrap();
        assert_eq!(after, before.replace("font-size = 12", "font-size = 16"));
        let entries = user_entries(&p);
        assert!(entries.contains(&("font-size".into(), "16".into())));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 틀린_값과_모르는_키와_줄바꿈은_파일을_건드리지_않는다() {
        let d = tmpdir("bad");
        let p = d.join("config");
        let before = "font-size = 12\n";
        std::fs::write(&p, before).unwrap();
        for args in [
            s(&["font-size", "abc"]),
            s(&["no-such-key", "1"]),
            s(&["font-size", "13\nkeybind = x=y"]),
            s(&["font-size"]),
            s(&["--reset"]),
            s(&["--reset", "bad\nkey"]),
        ] {
            assert!(run_set_config(&p, &args).is_err(), "{args:?}");
            assert_eq!(std::fs::read_to_string(&p).unwrap(), before, "{args:?}");
        }
        // 없는 파일은 거부된 값으로 만들어지지도 않는다
        let q = d.join("none/config");
        assert!(run_set_config(&q, &s(&["font-size", "abc"])).is_err());
        assert!(!q.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 설정_창에_없는_키는_쌓인_줄을_지우지_않게_거부한다() {
        // keybind·palette처럼 여러 줄이 쌓이는 키를 마지막 줄 규칙으로 고치면 앞 줄이 모두 사라진다
        let d = tmpdir("listkey");
        let p = d.join("config");
        let before = "keybind = super+t=new_tab\nkeybind = super+w=close_surface\npalette = 0=#000000\n";
        std::fs::write(&p, before).unwrap();
        for args in [
            s(&["keybind", "super+d=new_split:right"]),
            s(&["palette", "1=#ff0000"]),
            s(&["--reset", "keybind"]),
        ] {
            assert!(run_set_config(&p, &args).is_err(), "{args:?}");
            assert_eq!(std::fs::read_to_string(&p).unwrap(), before, "{args:?}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 초기화는_줄을_지우고_없는_파일은_만들지_않는다() {
        let d = tmpdir("reset");
        let p = d.join("config");
        std::fs::write(&p, "a = 1\nfont-size = 12\n# font-size = 3\nfont-size = 14\n").ok();
        std::fs::write(&p, "theme = Nord\nfont-size = 12\n# font-size = 3\nfont-size = 14\n").unwrap();
        run_set_config(&p, &s(&["--reset", "font-size"])).unwrap();
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "theme = Nord\n# font-size = 3\n");
        let q = d.join("none");
        run_set_config(&q, &s(&["--reset", "font-size"])).unwrap();
        assert!(!q.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn 권한을_지키고_임시_파일을_남기지_않는다() {
        use std::os::unix::fs::PermissionsExt;
        let d = tmpdir("perm");
        let p = d.join("config");
        std::fs::write(&p, "font-size = 12\n").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        run_set_config(&p, &s(&["font-size", "13"])).unwrap();
        assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
        let names: Vec<_> = std::fs::read_dir(&d)
            .unwrap()
            .flatten()
            .map(|e| e.file_name())
            .collect();
        assert_eq!(names.len(), 1, "{names:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn 심볼릭_링크는_링크_대신_가리키는_파일을_고친다() {
        let d = tmpdir("link");
        let real = d.join("real");
        std::fs::write(&real, "font-size = 12\n").unwrap();
        let link = d.join("config");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        run_set_config(&link, &s(&["font-size", "13"])).unwrap();
        assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "font-size = 13\n");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 스키마의_config_path와_값은_그_파일에서_온다() {
        let d = tmpdir("schema");
        let p = d.join("config");
        std::fs::write(&p, "font-size = 17\n").unwrap();
        let t = schema_text(&p, &[], &[]);
        let v: serde_json::Value = serde_json::from_str(&t).unwrap();
        assert_eq!(v["config_path"], p.to_string_lossy().as_ref());
        let size = v["groups"][0]["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["key"] == "font-size")
            .unwrap();
        assert_eq!(
            (size["value"].as_str(), size["set"].as_bool()),
            (Some("17"), Some(true))
        );
        assert!(t.ends_with('\n') && t.matches('\n').count() == 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn 글꼴_목록은_고정폭만_이름순으로_중복_없이() {
        let f = |fam: &str, mono: bool| bt_render::FaceEntry {
            family: fam.into(),
            name: fam.into(),
            monospaced: mono,
            bold: false,
            italic: false,
        };
        let v = mono_families(&[
            f("menlo", true),
            f("Arial", false),
            f("Courier", true),
            f("menlo", true),
        ]);
        assert_eq!(v, ["Courier", "menlo"]);
    }
}
