# 설정

Kkaebi는 Ghostty와 같은 문법으로 설정합니다. Ghostty를 깔지 않아도 됩니다. 글꼴과 테마를 앱에 넣어 두었고, Ghostty 설정은 원할 때만 가져옵니다(ADR-006).

macOS에서는 Cmd+,(메뉴 "설정…")로 설정 창을 열어 눈으로 보며 바꿉니다. 설정 파일을 직접 고치려면 메뉴 "설정 파일 열기…"나 설정 창의 "설정 파일 열기" 단추를 씁니다(앱 묶음이 아닌 실행과 Linux는 Cmd+,가 파일을 엽니다).

## 파일과 읽는 순서

뒤에 읽은 것이 앞을 덮습니다.

1. 기본값: JetBrains Mono 13, 바탕 `#282c34`, 글자 `#ffffff`, Tomorrow Night 팔레트, Nerd Font 기호(Ghostty 1.3 기본과 같은 값). 두 글꼴은 앱에 넣어 두었습니다([assets/fonts](../assets/fonts/README.md)).
2. Ghostty 설정 파일 — Kkaebi 설정에 `import-ghostty = true`를 쓴 경우만(기본 끔): `$XDG_CONFIG_HOME/ghostty/config`(`config.ghostty`), macOS는 `~/Library/Application Support/com.mitchellh.ghostty/config`(`config.ghostty`) 중 처음 찾은 하나.
3. Kkaebi 설정: `~/.config/kkaebi/config`(`$XDG_CONFIG_HOME` 따름)
4. 명령줄 `--<설정 키>=<값>`(예: `--font-size=20`, 값 없는 `--키`는 `true`). Ghostty와 같은 자리이고, 설정을 다시 읽을 때도 그대로 씁니다
5. 명령줄 `--config-file <파일>`(`--config-file=<파일>`도 됨)

`kkaebi --config-default-files=false`(Ghostty와 같은 명령줄 전용 키)를 주면 2·3번(기본 설정 파일)을 읽지 않고, 4·5번만 읽습니다. 설정을 다시 읽을 때도 같습니다. 설정 파일 안에 이 키를 써도 경고 없이 아무 일도 하지 않습니다(Ghostty와 같음). 값 없이 `--config-default-files`만 쓰면 켬(기본)입니다.

`kkaebi --session <파일>`(`--session=<파일>`도 됨)은 kitty처럼 세션 파일(탭·칸·폴더·명령을 손으로 쓴 시작 배치)로 시작합니다. 설정 `startup-session`을 덮어쓰는 것과 같고(4번 자리), `none`이면 설정의 `startup-session`도 쓰지 않습니다. 쓰는 법은 아래 "kitty 세션 파일" 절입니다.

모르는 설정 키와 `--`로 시작하지 않는 인자(macOS가 넘기는 `-AppleInterfaceStyle` 같은 것)는 앱을 멈추지 않고 경고로 남습니다(Ghostty와 같음).

`kkaebi --show-config`는 읽은 파일, 경고, 지금 적용된 값을 Ghostty 문법으로 보입니다. `+show-config --changes-only=false`와 같은 글(`theme` 줄 포함)이고 기본과의 비교는 없습니다.

## 명령줄 동작 `+동작`

`kkaebi +동작 [인자]`는 창을 띄우지 않고 일을 하고 끝납니다(Ghostty의 `ghostty +동작`). `+`로 시작하는 인자가 동작이고 자리는 가리지 않지만(`-e` 뒤는 프로그램의 인자), 동작은 하나만 줄 수 있습니다. 모르는 동작은 오류(종료 코드 1)입니다. `+help`가 목록을, `+동작 --help`가 그 동작의 설명을 보입니다. 기존 `--` 인자는 그대로입니다.

| 동작 | 하는 일 |
|---|---|
| `+version` | `kkaebi <버전>` 한 줄(`--version`과 같음). Ghostty처럼 빌드 정보를 늘어놓지는 않습니다 |
| `+help` | 동작 목록 |
| `+show-config` `[--default] [--changes-only[=false]] [--docs]` | Ghostty처럼 **기본과 다른 키만** 보입니다(`--changes-only`는 기본 true, `--changes-only=false`면 `--show-config`처럼 전부. 키 하나를 한 덩어리로 기본과 견주어, 줄 묶음이 다르면 그 키의 줄을 모두 보입니다(Ghostty `Config.changed`처럼. 그래서 `palette`를 하나만 바꿔도 256줄이 나옵니다). 기본에 있는데 지금 없는 키는 `키 = `로 드러납니다. `theme`을 썼으면 쓴 값 그대로(`light:…,dark:…` 포함) `theme = 값` 줄이 나오고, 테마가 정한 색도 바뀐 키라서 함께 나옵니다(Ghostty도 테마를 설정에 적용한 뒤 견줍니다). 한계: 키 묶음은 Ghostty처럼 기본 묶음까지 풀어 찍지 않고 쓴 `keybind` 줄(`keybind = clear` 포함)을 그대로 보입니다). `--default`는 파일을 읽지 않은 기본값 전체를 보이고 `--changes-only`는 거기에는 효과가 없습니다. `--docs`는 키 위에 이 문서 "지원하는 키" 표의 값·기본·메모를 `# ` 주석으로 답니다(`+explain-config`와 같은 표, 같은 키가 여러 줄이면 첫 줄 위에 한 번, 표에 없는 키는 설명 없이). `--config-file`, `--config-default-files`도 받습니다 |
| `+list-themes` `[--path] [--color=all\|dark\|light] [--plain]` | `이름 (resources)`(넣어 둔 것)·`이름 (user)`(`~/.config/kkaebi/themes`)를 이름순으로 한 줄씩. 사용자 테마가 이름이 같으면 이깁니다. `--path`는 사용자 테마 줄 끝에 파일 경로를 붙입니다(`이름 (user) /경로`). 넣어 둔 테마는 파일이 없어 경로를 붙이지 않고 `이름 (resources)` 그대로입니다. `--color`는 배경색의 밝기(0.2126 R + 0.7152 G + 0.0722 B, 0.5 미만이면 어두움)로 거릅니다. 배경을 `#rrggbb`로 읽지 못한 테마는 어둡다고 칩니다. 표준 입력과 출력이 모두 터미널이고 `--plain`이 아니면 **목록 대신 대화형 화면**을 띄웁니다(아래). 파이프로 넘기거나 `--plain`이면 위의 목록을 예전과 같은 바이트로 찍습니다 |
| `+validate-config` | 설정을 읽어 경고를 한 줄씩 표준 출력에 보이고, 경고가 있으면 종료 코드 1, 없으면 0. `--config-file`, `--config-default-files`와 함께 씁니다. `--config-file`로 준 파일이 없으면 오류(1)입니다 |
| `+edit-config` | `~/.config/kkaebi/config`(없으면 주석 한 줄로 만들고)를 `$VISUAL`(없거나 비면 `$EDITOR`)로 열고 편집기가 끝나길 기다려 그 종료 코드를 따릅니다. 편집기 값은 셸을 거치지 않고 빈칸·따옴표로 갈라 인자 배열로 넘깁니다(`code -w`는 됩니다. 셸 문법인 `;`·`$(…)`·`~`·환경 변수 풀이는 되지 않습니다). 둘 다 없으면 오류(1)입니다 |
| `+list-keybinds` `[--default] [--docs] [--plain]` | 지금 쓰는 키 묶음 표를 `keybind = 트리거=동작` 줄로 보입니다(기본 묶음 위에 설정을 얹은 결과, `--default`면 기본만). 표는 늘 평문이라 `--plain`은 받기만 하고, 동작 설명이 없어 `--docs`도 받기만 합니다. |
| `+list-actions` `[--docs] [--plain]` | 키 묶음이 받는 동작 이름을 한 줄에 하나씩. `--docs`(설명)는 받기만 합니다. |
| `+list-fonts` `[--family=이름] [--style=이름] [--bold] [--italic]` | 시스템 글꼴과 넣어 둔 글꼴을 집안별로. `--family`가 없으면 고정폭 글꼴만 보입니다. 얼굴 이름은 PostScript 이름입니다. |
| `+show-face` `--cp=번호 \| --string=글 [--style=regular\|bold\|italic\|bold_italic] [--presentation=text\|emoji]` | 글자가 어느 글꼴로 그려지는지(앱이 그릴 때의 대체 순서와 같고 설정 파일을 읽습니다). 번호는 10·`0x`·`0o`·`0b`진수. |
| `+list-colors` `[--plain]` | X11 색 이름 782개와 `#rrggbb`를 원래 대소문자로, 대소문자 무시 이름순으로(Ghostty `rgb.txt`와 같은 표). 설정의 색 값은 이 이름을 모두 받습니다. |
| `+explain-config` `<키>` (또는 `--option=<키>`, `--keybind=<동작>`) | 이 문서의 "지원하는 키" 표에서 그 키의 값·기본·메모를 보입니다. 모르는 이름이면 `Unknown: '이름'.`과 종료 코드 1. |
| `+settings-schema` | 설정 창이 그릴 항목과 지금 값을 JSON 한 덩어리로 표준 출력에 찍습니다(`version`, `config_path`, `groups[].items[]`: `key`·`title`·`help`·`type`·`default`·`value`·`set`와 종류별 `min`·`max`·`step`·`options`). `config_path`는 앱이 읽는 사용자 설정 파일(새 `kkaebi/config`, 없고 옛 `b-terminal/config`만 있으면 옛 것)이고, `value`는 그 파일에 적힌 값(없으면 기본값), `set`은 그 키가 실제로 적혀 있는지입니다. 글꼴 목록은 설치된 고정폭 글꼴입니다 |
| `+set-config` `<키> <값>` \| `--reset <키>` | 설정 창에 있는 키(`+settings-schema`의 키)의 값을 설정 해석기로 검사한 뒤 사용자 설정 파일의 그 키만 고칩니다. 같은 키가 여러 줄이면 마지막 줄을 고치고 앞 줄은 지우고(`font-family`는 첫 줄만 고침), 없으면 끝에 `키 = 값`을 더합니다. 주석·빈 줄·다른 키는 그대로 두고 임시 파일에 써 이름을 바꿔 덮습니다. 파일이 없으면 만듭니다. 모르는 키·읽지 못하는 값·줄바꿈이나 제어 문자가 든 값은 파일을 건드리지 않고 표준 오류에 한 줄과 종료 코드 1입니다. `config-file` 키와 `config-file`로 끌어온 파일은 고치지 않습니다. `--reset`은 그 키의 줄을 모두 지워 기본값으로 돌립니다(주석 처리된 줄은 둠) |

### `+list-themes` 대화형 화면

터미널에서 `kkaebi +list-themes`를 돌리면(Ghostty 1.4.0 `+list-themes`와 같은 키) 왼쪽에 테마 이름 목록, 오른쪽에 고른 테마의 미리보기(이름·경로, 팔레트 0~15 색 견본과 번호, 예시 코드, 굵게·기울임·밑줄 모양 문단)를 보입니다. 미리보기 색은 24비트 색으로 찍습니다. 설정 파일은 고치지 않습니다.

| 키 | 동작 |
|---|---|
| `k` `-` `↑` 휠 위 / `j` `+` `↓` 휠 아래 | 한 칸 위·아래 |
| `PgUp` `Ctrl-U` / `PgDn` `Ctrl-D` | 20칸 위·아래 |
| `Home` `g` / `End` `G` | 맨 위·맨 아래 |
| `/` | 찾기(낱말마다 흩어진 글자 순서가 맞으면 맞음, 대소문자 무시, 낱말은 빈칸으로 나눔). `Enter`·`Esc`로 닫고 `Ctrl-X`·`Ctrl-/`로 지움 |
| `f` | 밝음/어둠 거르기를 `all` → `dark` → `light`로 돌림(`--color`가 처음 값). 배경 밝기가 0.5 미만이면 어둡습니다 |
| `h` `x` / `d` | 팔레트 번호를 16진수·10진수로 |
| `c` / `C` | 테마 이름·파일 경로를 클립보드로 복사(OSC 52) |
| `Enter` | 고른 테마를 쓰려면 설정에 더할 `theme = 이름` 줄을 보여 줍니다. 여기서 `w`를 누르면 `auto/theme.ghostty`(설정 파일과 같은 폴더)에 그 한 줄을 쓰고, 설정 파일에 `config-file = ?auto/theme.ghostty`를 더하라고 알려 줍니다. 설정 파일은 건드리지 않습니다 |
| `?` `F1` `Ctrl-H` | 도움말 |
| `q` `Esc` `Ctrl-C` | 끝냄. 저장 화면을 열었던 테마가 있으면 끝난 뒤에 `theme = 이름` 줄을 한 번 찍어 줍니다 |

Ghostty와 다른 점:

- 화면 글은 한국어입니다.
- 이름 위에 링크(OSC 8)를 걸지 않습니다.
- 테마 파일의 문제 목록(diagnostics)은 보이지 않습니다(읽지 못한 파일만 오류 칸을 보임).
- 밝은/어두운 화면 색은 시스템 모양을 따릅니다(Ghostty는 터미널의 색 구성표 보고를 구독).
- 끝난 뒤 `theme = 이름`을 찍습니다.

그 밖의 동작:

- 창 크기가 바뀌면 0.5초 안에 다시 그립니다.
- 터미널 설정(원시 모드·대체 화면·마우스)은 끝나거나 패닉·SIGTERM·SIGHUP이 와도 원래대로 돌려 놓습니다.
- 테마 이름과 경로의 제어 문자는 화면에 찍기 전에 지웁니다.

Linux 전용인 `+new-window`·`+ssh-cache`·`+crash-report`·`+boo`는 두지 않습니다.

## 문법

```
# 주석
font-family = D2Coding
font-family = Apple SD Gothic Neo   # 여러 번 쓰면 뒤는 대체 글꼴
font-size = 15
theme = Dracula                     # 또는 light:GitHub Light Default,dark:GitHub Dark
background = #1e1e2e
palette = 1=#f38ba8
config-file = ?~/.config/kkaebi/local   # ?가 붙으면 없어도 된다
```

- 값의 큰따옴표는 벗깁니다. 같은 키를 여러 번 쓰면 마지막 값이 이깁니다(`font-family`·`font-feature`·`palette`·`keybind`·`command-palette-entry`는 쌓입니다).
- 모르는 키와 읽지 못한 값은 버리고 경고로 남깁니다. 앱 로그와 `--show-config`에 보입니다.

## 지원하는 키

| 키 | 값 | 기본 | 메모 |
|---|---|---|---|
| `font-family` | 글꼴 이름(여러 번) | 넣어 둔 JetBrains Mono | 첫째가 기본, 나머지는 대체 글꼴(그 뒤에 한글·기호 기본 대체 글꼴이 붙음) |
| `font-family-bold` / `-italic` / `-bold-italic` | 글꼴 이름 | 기본 글꼴의 그 꼴 | |
| `font-feature` | 글꼴 기능(여러 번, 쉼표로 여럿): `-calt` 끔, `ss01` 켬, `cv01=2` 값 | 글꼴의 기본(calt·liga 켬) | 합자(`->` `!=` `===`)를 끄려면 `-calt`(JetBrains Mono·Fira Code). 커서 칸에서는 합자를 풀어 보입니다. 쓸 수 있는 모양: `calt`·`+calt`·`calt on`·`calt=1`(켬), `-calt`·`calt off`·`calt=0`(끔), `ss01=2`·`ss01 2`(값), 이름을 따옴표로 감싸도 됩니다(`"calt" off`). 읽지 못하는 설정은 경고하고 넘깁니다. 빈 값이면 지움 |
| `font-size` | 포인트 | `13` | 새 창의 처음 크기(`window-inherit-font-size = false`면 늘). Cmd-= / Cmd-- / Cmd-0은 고른 칸만 바꿉니다(Ghostty처럼 칸마다 크기가 따로입니다). 설정을 다시 읽을 때 이 값이 바뀌었으면 모든 칸이 새 값으로 바뀌고, 안 바뀌었으면 칸마다 고른 크기를 그대로 둡니다 |
| `adjust-cell-height` / `adjust-cell-width` | `10%` 또는 포인트(`2`, `-1`) | 없음 | 높이를 바꾸면 글자를 가운데에 둡니다 |
| `adjust-font-baseline` | `10%` 또는 포인트 | 없음 | 셀 아래에서 기준선까지의 거리를 바꿉니다. 늘리면 글자가 위로 올라갑니다 |
| `adjust-underline-position` / `adjust-strikethrough-position` / `adjust-overline-position` | `10%` 또는 포인트 | 없음 | 셀 위에서 그 줄 위 가장자리까지의 거리. 늘리면 줄이 아래로 내려가고, 줄이 셀 안에 들어가게 자릅니다. 밑줄은 곧은 줄·이중·물결·점·파선 다섯 모양 모두에 적용됩니다. 윗줄(SGR 53)의 기본 자리는 셀 맨 위입니다 |
| `adjust-underline-thickness` / `adjust-strikethrough-thickness` / `adjust-overline-thickness` | `10%` 또는 포인트 | 없음 | 줄 두께. 1픽셀 아래로는 내려가지 않습니다(밑줄 다섯 모양 모두). 윗줄(SGR 53)은 글자색으로 긋고 SGR 55·0이 끕니다 |
| `adjust-cursor-height` | `10%` 또는 포인트 | 없음 | 모든 커서 꼴의 높이. 셀 가운데에 두고 셀 높이를 넘기지 않습니다. 밑줄 커서는 커서 아래에 붙습니다 |
| `adjust-cursor-thickness` | `10%` 또는 포인트 | 없음 | 막대 커서와 속 빈 네모 커서의 선 두께. 밑줄 커서 두께는 바꾸지 않습니다 |
| `adjust-box-thickness` | `10%` 또는 포인트 | 없음 | 상자 선(`─` `│` 등)의 선 두께 |
| `font-variation` / `-bold` / `-italic` / `-bold-italic` | `축=값`(여러 번, 예 `wght=500`) | 없음 | 가변 글꼴의 축. 축 이름은 네 글자입니다. `font-variation`은 모든 꼴에, 나머지는 그 꼴에만 더합니다(같은 축이면 꼴별 값이 이김). 글꼴이 지원하지 않는 축이나 범위 밖 값은 글꼴이 알아서 무시하거나 자릅니다. 기본 글꼴의 네 꼴에만 적용하고 대체 글꼴에는 적용하지 않습니다. 칸 크기를 잴 때는 반영하지 않습니다. 빈 값이면 그 목록을 비웁니다 |
| `font-style` / `-bold` / `-italic` / `-bold-italic` | 글꼴이 알리는 스타일 이름(예 `Heavy`), `false`, `default` | `default` | 그 꼴에 쓸 스타일을 이름으로 고릅니다(대소문자 무시). 찾는 글꼴은 그 꼴의 `font-family-*`, 없으면 기본 글꼴이고, 못 찾으면 `default`처럼 알아서 고릅니다. `false`는 그 꼴을 끄고 보통 꼴로 그립니다(`font-style = false`는 보통 꼴을 끌 수 없어 무시). 굵게·기울임 꼴이 없을 때의 합성은 `font-synthetic-style`입니다. 빈 값이면 `default` |
| `font-codepoint-map` | `U+3000-U+9FFF=글꼴 이름`(여러 번, 한 글꼴에 여러 범위는 쉼표 `U+AC00,U+E0A0-U+E0B3=…`) | 없음 | 그 범위 글자를 정한 글꼴에서 먼저 찾습니다. 글자는 큰 `U+` 다음 16진수입니다. 여러 번 쓰면 쌓이고 겹치면 뒤에 쓴 것이 이깁니다. 정한 글꼴이 없거나 그 글자가 없으면 보통 차례로 찾고, 이 글자는 합자로 묶지 않습니다. 굵게·기울임은 그 글꼴의 해당 꼴을 씁니다. 읽지 못하는 줄은 경고하고 건너뜁니다. 빈 값이면 지움 |
| `font-synthetic-style` | `true`, `false`, 쉼표 목록 `bold`·`italic`·`bold-italic`(앞에 `no-`면 끔) | 모두 켬 | 글꼴에 굵은·기울임 꼴이 **없을 때** 합성합니다: 굵게는 윤곽을 부풀리고(글자 크기의 1/90px, 넣어 둔 JetBrains Mono로 보통 꼴보다 먹이 약 27% 늘게 맞춤), 기울임은 10도 비틉니다. 굵은 기울임은 둘 다. 글꼴에 그 꼴이 있으면(굵기 600 이상, 기울임·비스듬함 표시, 또는 가변 글꼴이면 그 축에 `font-variation-*`로 값을 준 경우) 합성하지 않습니다. `font-family-bold` 등으로 꼴의 글꼴을 따로 정했거나 `font-style-*`에 이름을 줬으면 그 꼴로 보고 합성하지 않으며, `font-style-* = false`로 끈 꼴은 보통 꼴 그대로입니다. 끄면 없는 꼴은 보통 꼴로 그립니다. `bold-italic`은 따로 켜고 끕니다(`no-bold`만으로는 굵은 기울임이 안 꺼집니다). 대체 글꼴·`font-codepoint-map` 글꼴의 글자에는 합성하지 않습니다 |
| `font-thicken` | `true`, `false` | `false` | 글자를 두껍게 그립니다. Ghostty에서는 macOS 전용이지만 Kkaebi는 윤곽을 부풀리는 방식(swash `embolden`)이라 어느 OS에서나 됩니다. macOS의 두껍게 그리기(CoreText)와 알고리즘이 달라 모양이 똑같지는 않습니다 |
| `font-thicken-strength` | 0~255 | `255` | `font-thicken` 강도. Ghostty처럼 `0`도 두껍게 하는 가장 약한 값이고(끄는 값이 아님), `font-thicken = false`면 효과가 없습니다. 부풀리는 양은 `(0.015 + 0.05 × 강도/255) × 화면 배율`px입니다. 배율 2에서 JetBrains Mono 'a'의 먹이 `0`은 약 3%, `255`는 약 12.5% 늘었습니다(한 글자로 잰 값, macOS 두껍게 그리기와 견준 값 아님). 범위 밖이면 경고하고 앞 값을 둡니다 |
| `window-title-font-family` | 글꼴 이름 | 비움(macOS: 시스템 UI 글꼴, 그 밖: 터미널 글꼴) | 탭 줄 제목을 그릴 글꼴입니다. 고정폭이 아니어도 되고, 글자마다 글꼴이 정한 폭으로 자리를 잡아 탭 너비·잘림(`…`)도 그 실제 폭으로 셉니다. 글꼴 크기는 13pt(Ghostty처럼 시스템 기본 크기)이고 터미널 글꼴 크기(`font-size`, 확대·축소)를 따르지 않습니다. 탭 줄의 높이·구분선·안 읽음 점·진행 막대도 이 글꼴 기준이라 터미널 글꼴을 키워도 같습니다(탭 폭에는 상한이 없고 창 폭을 탭 수로 고르게 나눕니다). 제목 글꼴에 없는 글자(한글·기호·이모지)는 터미널 기본 글꼴 다음 터미널과 같은 대체 순서로 찾고, 제목 글꼴이 비례폭이면 한글은 그 대체 글꼴의 폭, 색 이모지는 그려지는 글리프 폭만큼 나아갑니다(고정폭이면 터미널처럼 두 칸). 없는 이름이면 경고하고 터미널 글꼴로 그립니다. 비우면 macOS에서는 시스템 UI 글꼴(SF, `.SF NS`·`System Font` 이름으로 찾습니다)로 그리고, 찾지 못하면 경고 없이 터미널 글꼴로 그립니다. 설정을 다시 읽으면 바뀝니다. macOS 창 제목 막대(AppKit이 그리는 제목)와 확인 막대·팔레트 같은 다른 화면 글은 바뀌지 않습니다. 제목 글꼴을 읽지 못해 터미널 글꼴로 그릴 때는 탭 줄도 터미널 글꼴 기준으로 셉니다 |
| `font-shaping-break` | `cursor`, `no-cursor`, `true`, `false` | `cursor` | 합자를 끊는 자리. `cursor`는 커서 칸에서 합자를 풀어 보입니다. `no-cursor`면 커서 밑에서도 합자를 유지합니다 |
| `adjust-icon-height` | `10%` 또는 포인트 | 없음 | Nerd Font 아이콘(사설 영역 글자, 파워라인 도형 U+E0B0~U+E0D7 제외)이 넘지 않을 높이를 셀 높이 기준으로 바꿉니다. 양수는 키우고 음수는 줄이며 원래 자리의 가운데에 둡니다. 키울 때는 칸 폭에서 멈추고, 이미 칸보다 넓은 아이콘은 더 키우지 않습니다(Ghostty의 아이콘 맞춤 표를 그대로 옮기지는 않았습니다) |
| `theme` | 테마 이름, 절대 경로(`~/`로 시작하면 홈 기준, Ghostty 1.4), `light:…,dark:…` | 없음 | 찾는 곳: `~/.config/kkaebi/themes`, 그다음 앱에 넣어 둔 913개([assets/themes-README.md](../assets/themes-README.md), `kkaebi --list-themes`). 이름은 띄어쓰기·대소문자를 무시합니다(`Tokyo Night` = `TokyoNight`). `light:…,dark:…`는 시스템이 밝음·어두움을 바꾸면 열려 있는 모든 창·칸에서 바로 다시 골라집니다(설정 파일은 다시 읽지 않고, 테마 파일만 다시 읽음). 테마가 하나뿐이면 색은 그대로입니다(모드 2031을 켠 칸에는 시스템 모양이 바뀌었다고 알립니다, 아래 "색 구성표 보고") |
| `background` / `foreground` | 색 값 | Ghostty 기본 | 테마 위에 덮습니다. 색 값은 Ghostty처럼 `#rgb`·`#rrggbb`·`#rrrgggbbb`·`#rrrrggggbbbb`, `#` 없는 `rgb`·`rrggbb`, `rgb:r/g/b`, `rgbi:r/g/b`, X11 색 이름(`+list-colors`의 782개, 대소문자 무시, 이름 안 빈칸은 표대로)입니다. 이 문서의 모든 색 키가 같은 값을 받습니다. 읽지 못하는 값은 경고하고 기본값을 둡니다. `#fff`는 `#ffffff`입니다(터미널 색 OSC는 xterm처럼 `#f0f0f0`) |
| `palette` | `N=색 값`(N은 0~255, 10진수나 `0x`·`0o`·`0b`) | Ghostty 기본 | 16~255번은 xterm 표이고, `palette-generate`를 켜면 만든 색입니다. 직접 정한 번호가 늘 이깁니다 |
| `broadcast-group-colors` | `N=색 값`(N은 0~15, 되풀이) | 열여섯 색(0번 주황 `#ff7800`, 1번 파랑 `#3584e4` …) | 입력 함께 보내기 묶음 N의 테두리 색입니다. `palette`처럼 되풀이해 정한 번호만 바꿉니다. Ghostty 열린 PR #13745의 같은 이름 설정을 따랐고, 기본 열여섯 색도 그 PR과 같습니다 |
| `cursor-color` / `cursor-text` | 색 값, `cell-foreground`, `cell-background` | 정하지 않음(지금 글자색 / 지금 바탕색) | 정하지 않으면 `foreground`·`background`, OSC 10·11로 바꾼 지금 색을 따릅니다. 커서색은 OSC 12로 정한 색이 가장 앞서고 OSC 112로 되돌립니다. `cell-*`는 커서 칸의 글자색·바탕색을 씁니다(예: `cursor-color = cell-foreground`, `cursor-text = cell-background`면 칸을 뒤집은 모양) |
| `cursor-opacity` | `0`~`1` | `1` | 커서 불투명도. 1보다 작으면 칸 위에 섞어 그리고, 블록 커서 위 글자색도 그만큼 섞습니다 |
| `cursor-trail` | 밀리초(정수, 0이면 끔) | `0`(끔) | 커서 흔적(kitty `cursor_trail`, Ghostty 1.4.0에는 내장이 없음). 커서가 멀리 뛰면 네 꼭짓점이 서로 다른 속도로 따라오는 사각형이 커서 뒤에 남았다가 사라집니다. 값은 흔적이 시작되는 시점입니다: 커서가 이 밀리초 넘게 가만히 있은 뒤의 이동만 따라가므로 복잡한 화면 갱신 중 커서가 이리저리 튀어도 흔적이 생기지 않습니다. 고른 칸의 커서만 따라가고(분할 칸을 오갈 때 칸을 넘는 흔적은 없음) 글자 위에 알파로 덮습니다. 흔적이 움직이는 동안(대개 0.5초 안)만 약 8ms마다 다시 그리고 끝나면 깨우지 않습니다. 커서가 보이지 않는 동안(DECTCEM 끔, 스크롤해 올라가 있음)에는 불투명도가 `cursor-trail-decay`의 느린 값에 걸쳐 0으로 줄어들어 흔적이 사라집니다. 커서 깜빡임·창 초점은 흔적을 멈추지 않습니다(kitty와 같음). 글자 크기·창 크기가 바뀌면 흔적 없이 커서에 붙습니다. 예: `cursor-trail = 3` |
| `cursor-trail-decay` | 수 둘(초, 공백으로 가름) | `0.1 0.4` | 흔적이 커서를 따라잡는 시간(kitty `cursor_trail_decay`). 앞 값은 가장 빨리 따라붙는 꼭짓점(커서 쪽으로 향한 것), 뒤 값은 가장 느린 꼭짓점이 남은 거리의 1/1024로 줄어드는 시간입니다. 작을수록 빨리 사라집니다. 뒤 값이 앞 값보다 작으면 앞 값에 맞추고 음수는 0입니다 |
| `cursor-trail-start-threshold` | 정수 하나 또는 둘(칸 수) | `2` | 흔적을 시작하는 최소 이동(kitty `cursor_trail_start_threshold`). 하나면 가로·세로 같이, 둘이면 가로 세로입니다. 커서가 가로·세로 모두 이 칸 수 이하로 옮기면 흔적이 없어 글자를 칠 때나 한 줄 내려갈 때는 흔적이 나지 않습니다. 0이면 한 칸 옮겨도 흔적이 납니다. kitty의 끝 낱말 `prompt`(셸 통합이 있는 프롬프트에서만 흔적)는 아직 받지 않아 경고합니다 |
| `cursor-trail-color` | 색 값, `none` | `none` | 흔적 색(kitty `cursor_trail_color`). `none`이면 커서 색(`cursor-color`, `cell-*` 포함)을 씁니다. 불투명도는 따로 정하지 않고 움직임에 따라 줄어듭니다 |
| `cursor-click-to-move` | `true` `false` | `true` | 프롬프트를 한 번 누르면 셸이 밝힌 방식으로 커서를 옮기게 합니다. **셸이 OSC 133;A에 `cl=`이나 `click_events=`를 밝힌 화면에서만** 동작합니다(번들 zsh·bash 셸 통합은 `cl=line`을 밝힙니다). `cl=`이면 입력 칸(OSC 133;B 뒤에 쓴 칸)만 세어 ←·→를 보내고(넓은 글자는 한 번, 줄 넘김으로 이어진 입력 줄은 한 줄, 입력 끝 뒤를 누르면 끝까지, 프롬프트 글은 건너뜀. 프로그램이 DECCKM을 켰으면 `ESC O D`·`ESC O C`), `click_events=1`이면 화면 칸 `ESC [ < 0 ; 칸 ; 줄 M`을, `2`이면 줄을 프롬프트 첫 줄 기준으로 바꿔 보냅니다(셸이 처리). 커서가 프롬프트에 있지 않을 때, 눌린 자리가 커서의 프롬프트보다 위일 때, 대체 화면, 끌거나 고른 글이 있을 때, 읽기 전용 칸, 명령이 도는 중에는 보내지 않습니다. 표지를 밝히지 않는 셸에서는 동작하지 않습니다 |
| `scroll-to-bottom` | `keystroke` `output` (쉼표로 이음, 앞에 `no-`를 붙이면 끔), `true` `false` | `keystroke, no-output` | Ghostty 값. 스크롤해 올라가 있을 때 언제 맨 아래로 돌아갈지. `keystroke`는 키를 치거나 붙여넣어 칸에 글을 보낼 때(앱 단축키·수식 키만 누른 것은 아님), `output`은 새 출력이 올 때. `output`을 켜면 로그를 거슬러 읽는 중에도 출력이 오면 맨 아래로 끌려갑니다. 적지 않은 쪽은 기본값, 모르는 이름이 있으면 경고하고 기본값 |
| `title-report` | `true` `false` | `false` | 프로그램이 창 제목을 묻는 질의(CSI 21 t)에 제목으로 답합니다(제어 문자는 지움). 제목은 출력이 정하므로 답이 셸 입력이 되어 명령이 될 수 있어 기본으로 끕니다. 새로 연 칸부터 적용 |
| `grapheme-width-method` | `unicode` `legacy` | `unicode` | Ghostty 값. 이모지 묶음(👨‍👩‍👧 ZWJ, ❤️ U+FE0F, 🇰🇷 국기, 👍🏽 피부색)의 폭을 어떻게 셀지. `unicode`는 묶음 하나를 한 글자처럼 두 칸으로 세고, `legacy`는 글자(코드포인트)마다 센 옛 폭입니다. 프로그램이 DECSET 2027(`ESC[?2027h`)로 켜고 DECRST로 끌 수 있고 DECRQM(`ESC[?2027$p`)으로 상태를 물을 수 있으며, 이 값은 그 처음 상태를 정합니다. 새로 연 칸부터 적용 |
| `ambiguous-width` | `narrow` `wide` (`1` `2`도 받음) | `narrow` | 동아시아 모호 폭(East Asian Ambiguous) 글자(①, ※, ○, ─, ·, ¡ 같은 것)를 몇 칸으로 셀지. 기본 `narrow`는 한 칸이고 지금까지와 같습니다. `wide`는 두 칸으로 세어, 이 폭을 쓰는 CJK 콘솔 프로그램과 맞춥니다. **Ghostty·kitty에는 없는 설정**이고 WezTerm(`treat_east_asian_ambiguous_width_as_wide`)·iTerm2("Ambiguous characters are double-width")·Windows Terminal(`compatibility.ambiguousWidth`)에 있습니다. 폭은 엔진 한 곳에서 정하므로 그리기·커서·줄 끝 접기·고르기·복사·찾기가 같은 폭을 따릅니다. 한글·이모지는 그대로입니다. 모드 2027(`grapheme-width-method`)을 켠 채든 끈 채든 같은 값을 따릅니다. **안에서 도는 프로그램과 폭이 맞아야 합니다**: nvim은 `set ambiwidth=double`, tmux는 `utf8` 폭 설정과 로케일, 셸·`wcwidth` 라이브러리(`RUNEWIDTH_EASTASIAN=1` 같은 것)도 같게 맞추지 않으면 줄이 어긋나고 TUI의 테두리·상태 줄이 깨질 수 있습니다(`wide`로 두면 상자 그림 ─│도 두 칸이라 TUI 테두리가 넓어집니다). 그리스·키릴 글자(Ω, Ж)는 `unicode-width`가 모호 폭 표에서 한 칸으로 두어 `wide`에서도 한 칸입니다(nvim `ambiwidth=double`은 두 칸으로 셉니다). 설정을 다시 읽으면 열려 있는 칸에도 적용되지만 이미 찍힌 글은 그대로 두고 이 뒤에 찍는 글부터 따릅니다 |
| `osc-color-report-format` | `none` `8-bit` `16-bit` | `16-bit` | 프로그램이 색을 묻는 질의(OSC 4·10·11)에 답하는 꼴(답은 프로그램이 바꾼 지금 색이고, 바꾸지 않았으면 테마 색). kitty 색 OSC 21의 답은 이 설정과 상관없이 늘 8비트 꼴로 답합니다(Ghostty와 같음). `none`은 답하지 않고, `8-bit`는 `rgb:RR/GG/BB`, `16-bit`는 `rgb:RRRR/GGGG/BBBB`입니다. 새로 연 칸부터 적용 |
| `enquiry-response` | 글(따옴표로 감싸도 됨) | (빈 값) | 프로그램이 ENQ(0x05)를 보내면 PTY로 돌려보낼 글. 비어 있으면 답하지 않습니다. 글은 설정이 정하고 출력이 정하지 못합니다. 줄바꿈 같은 이스케이프는 풀지 않고 적은 그대로 보냅니다. 새로 연 칸부터 적용 |
| `vt-kam-allowed` | `true` `false` | `false` | 프로그램이 키보드 잠금 모드(KAM, `CSI 2 h`)로 사람의 키 입력을 막을 수 있게 합니다. `CSI 2 l`이나 초기화(RIS)로 풀리고, 잠가 놓고 죽은 프로그램이 있으면 그 탭은 입력을 받지 못하니(탭 닫기·앱 단축키는 됩니다) 필요한 사람만 켜세요. 꺼져 있어도 `CSI 2 h`는 모드 상태로 남아 DECRQM(`CSI 2 $ p`)이 `1`을 답합니다(Ghostty와 같음). 새로 연 칸부터 적용 |
| `vt-window-resize-allowed` | `true` `false` | `false` | 프로그램이 `CSI 8 ; 행 ; 열 t`로 창 크기를 바꾸게 합니다. 0이나 빠진 쪽은 그대로 두고, 40열 × 10행보다 작게는 줄이지 않고 화면보다 크게는 키우지 않습니다. 창에 탭이 하나이고 분할이 없고 퀵 터미널·전체 화면·최대화가 아닐 때만 따릅니다. 새로 연 칸부터 적용 |
| `vt-xt-checksum-report` | `true` `false` | `false` | 프로그램이 DECRQCRA(`CSI Pi ; Pg ; Pt ; Pl ; Pb ; Pr * y`)로 화면 사각 영역의 체크섬을 물으면 `DCS Pi ! ~ XXXX ST`로 답합니다. 터미널 시험 도구(esctest·vttest)가 화면 내용을 확인하는 데 씁니다. **기본은 꺼짐**입니다. 칸 하나씩 물으면 화면 전체(다른 프로그램의 출력 포함)를 읽어 갈 수 있기 때문입니다. 꺼져 있으면 답하지 않고 XTCHECKSUM(`CSI Ps # y`)도 무시합니다. 쪽 번호(Pg)는 한 쪽뿐이라 무시합니다. 읽기 전용 칸도 답합니다. 새로 연 칸부터 적용(`btctl reload-config`는 돌고 있는 칸을 바꾸지 않습니다) |
| `vt-xt-checksum-extension` | `negate` `attributes` `trim` `undrawn` `full`(앞에 `no-`, 쉼표로 이음, `true`·`false`는 모두 켬·끔) | `negate,attributes,trim,no-undrawn,no-full` | 체크섬 계산법의 기본이며 초기화(RIS)·소프트 리셋(DECSTR) 뒤에 이 값으로 돌아옵니다(프로그램이 XTCHECKSUM으로 바꾼 것은 그때까지). 기본은 DEC 단말의 계산입니다. `negate` 합을 뒤집음, `attributes` 칸마다 굵게·밑줄·반전·숨김을 더함, `trim` 첫 칸이 아닌 일반 빈칸을 뺌, `undrawn` 쓴 적 없는 칸을 빈칸으로 셈, `full` DEC 8비트 값 대신 코드포인트 전체. esctest의 `--xterm-checksum`은 `no-negate,no-attributes,no-trim,full`입니다. 쓴 적 없는 칸은 글자를 찍은 적 없는 칸(지우거나 밀어서 생긴 칸, 탭이 지나간 칸)이고 찍은 빈칸은 쓴 칸입니다(Ghostty와 같음). 칸마다 더하는 표시에는 깜박임(0x40)·DECSCA 보호(0x04)도 들어갑니다. 원점 모드(DECOM)에서는 위 여백·왼쪽 여백(DECSLRM)을 읽습니다. 새로 연 칸부터 적용 |
| `term` | 글 | `xterm-256color` | 칸의 `TERM` 값. **Ghostty의 기본은 `xterm-ghostty`지만 Kkaebi에는 그 terminfo가 없어** 지금 값(`xterm-256color`)을 지킵니다. 많은 시스템이 `xterm-ghostty`를 몰라 `tput`·`vim`이 깨질 수 있으니, 그 terminfo를 직접 깔았을 때만 바꾸세요. 빈 값은 기본으로 되돌립니다. 프로그램이 XTGETTCAP(`DCS + q 544E ST`)으로 `TN`을 물으면 이 값을 답합니다. `env = TERM=…`가 이 값보다 이깁니다. 새로 연 칸부터 적용 |
| `env` | `KEY=VALUE` (여러 번) | (없음) | 칸을 띄울 때 환경에 더할 변수. 같은 키를 또 쓰면 덮고, `KEY=`는 맵에서 그 키를 지우고(앱이 물려받은 환경 변수를 지우지는 않습니다), 빈 값(`env =`)은 맵 전체를 비웁니다. **Kkaebi가 넣는 변수(`TERM`·`COLORTERM`·`TERM_PROGRAM`·`BT_SOCKET`·`BT_TAB_ID`·셸 통합의 `ZDOTDIR`)와 겹치면 `env`가 이깁니다**(Ghostty와 같음). `BT_SOCKET`·`BT_TAB_ID`·`ZDOTDIR`을 덮으면 `btctl`이나 셸 통합이 안 될 수 있습니다. 새로 연 칸부터 적용 |
| `input` | `raw:글` `path:파일` 또는 접두사 없는 글 (여러 번) | (없음) | 새 칸을 띄운 직후 PTY에 보낼 데이터. 모든 새 칸(탭·창·분할)에 보내고, 여러 줄은 사이에 줄바꿈 없이 이어 붙입니다. `raw:`는 Zig 문자열 이스케이프(`\n \r \t \\ \' \"`, `\xNN` 바이트, `\u{코드포인트}`)를 풀고 그 밖의 `\`는 경고합니다. `path:`는 보통 파일만 읽고(상대 경로는 설정 파일 폴더 기준, `~/` 지원) 칸을 띄울 때마다 읽습니다. **`raw:`와 파일을 합친 크기는 10MiB까지**이고, 파일이 없거나 못 읽거나 상한을 넘으면 경고(로그)하고 하나도 보내지 않습니다. 제어 문자가 셸에서 명령을 실행시킬 수 있으니 조심하세요. 값은 설정만 정하고 터미널 출력은 바꾸지 못합니다. 빈 값은 목록을 비웁니다. 새로 연 칸부터 적용 |
| `image-storage-limit` | 바이트(0 이상 4294967295 이하) | `320000000` | kitty 그림을 저장하는 총량. 넘으면 Ghostty와 같은 차례로 쫓아내고(임시 표시(`N=1`)이고 자리가 없는 그림 → 자리가 없는 그림 → 임시이고 자리가 있는 그림 → 자리가 있는 그림, 같은 급이면 오래된 것부터), 그림 한 장이 이보다 크면 `ENOSPC`로 거절합니다. `0`이면 그림 프로토콜을 쓰지 않고 질의에도 답하지 않습니다. Ghostty는 주 화면·대체 화면에 따로 적용하지만 Kkaebi는 칸 하나에 하나입니다. 한 장 64MiB·한 변 10000px·그림 4096개 같은 다른 상한은 그대로입니다. 화면 지우기(`ESC[2J`·`ESC[22J`)는 그 화면에서 자리가 없는 그림 자료도 지웁니다. 조각(`m=1`) 전송 중에 지우기(`a=d`)나 직접 전송이 아닌 전송이 오면 받던 전송을 버리고 바꾸려던 옛 그림(첫 조각의 `i=`)도 지웁니다. 질의(`a=q`)·놓기(`a=p`)는 받던 전송을 건드리지 않고 따로 실행하며 조각이 자료 상한을 넘어 거절될 때도 옛 그림을 지웁니다. 파일 전송(`t=f`)은 `f=100`(PNG)일 때만 받습니다(다른 `f`는 파일을 열기 전에 `EINVAL`이라 파일의 존재·크기가 새지 않습니다. Ghostty는 원시 형식도 받으므로 다릅니다). 절대 경로의 일반 파일만 48MiB까지 읽고(`/proc/`·`/sys/`·`/dev/` 거절, `/dev/shm/` 예외, 심볼릭 링크는 따라가되 실제 경로를 같은 목록으로 거릅니다. `O`·`S`를 따르고, 실패는 모두 `EINVAL`), 임시 파일(`t=t`)·공유 메모리(`t=s`)는 거절합니다. 원격 셸이 보낸 `t=f`도 이 컴퓨터의 파일을 가리킵니다. 기능 질의(`a=q`에 `e=`)에는 Kkaebi가 따르는 키(`f o s t v`, 놓기의 `c r C U P Q H V`, 지우기의 `d`, 애니메이션 동작 `f a c`의 키)만 답하고 하지 않는 기능은 답하지 않습니다. 가상 배치(`U=1`)는 자리표시 글자가 그림을 보여 주는 한 줄 조각마다 그림 하나로 세어 그리는 양 상한(보이는 칸 넓이의 4배)에 함께 듭니다. 애니메이션 프레임(`a=f`)은 그림 크기의 RGBA로 미리 합성해 이 총량에 함께 세고(프레임마다 고정 128바이트를 더함), 총량이 모자라면 프레임을 받는 그림 말고 위와 같은 차례로 버리며, 그림 하나와 이 프레임이 상한에 안 들어가면 다른 그림을 버리지 않고 `ENOSPC`로 거절합니다. 새로 연 칸부터 적용 |
| `clipboard-write-limit-bytes` | 바이트 또는 `unlimited` | `67108864` | 프로그램의 클립보드 쓰기 한 번의 크기 상한(`0`은 빈 글 말고 모두 거절). Ghostty에서는 kitty 클립보드(OSC 5522)에만 걸리지만 Kkaebi는 OSC 52와 OSC 5522 둘 다에 겁니다(5522는 별칭 사본까지 합친 크기로 세고, 넘으면 `EFBIG`). 1MiB 고정 상한이 따로 있어 이 값은 그보다 줄이기만 하고(`unlimited`여도 1MiB), 설정을 다시 읽으면 바로 반영됩니다. 5522의 상한은 칸을 띄울 때 정해집니다 |
| `clipboard-codepoint-map` | `범위=바꿀 글`(여러 번). 범위는 `U+2500`, `U+2500-U+257F`, 쉼표로 이은 목록. 바꿀 글은 `U+002D` 하나이거나 아무 글 | 없음 | 복사할 때 글자를 바꿉니다(예 `U+2500=U+002D`, `U+03A3=SUM`). 겹치면 나중에 적은 것이 이기고, 바꿀 글이 비어 있으면 그 글자를 지우고, 값이 비면 목록을 비웁니다. 글을 복사하는 동작(`copy_to_clipboard`의 네 형식 모두)에만 적용하고 파일로 뽑는 동작, 링크 복사와 프로그램의 OSC 52 쓰기에는 적용하지 않습니다 |
| `selection-background` / `selection-foreground` | 색 값, `cell-foreground`, `cell-background` | 정하지 않음(바탕 = 지금 글자색, 글자 = 지금 바탕색) | 정하지 않으면 `foreground`·`background`와 OSC 10·11로 바꾼 지금 색에서 나와 색을 뒤집은 모양입니다. `cell-*`는 고른 칸 하나하나의 글자색·바탕색을 씁니다(반전 칸은 보이는 색 기준). 예: `selection-background = cell-foreground`, `selection-foreground = cell-background`면 칸마다 색을 뒤집은 모양. 같은 키를 여러 줄 적으면 나중 줄이 이기고, 빈 값은 정하지 않음으로 되돌리며, 읽지 못하는 값은 경고하고 앞 값을 둡니다 |
| `cursor-invert-fg-bg` / `selection-invert-fg-bg` | `true` / `false` | 아무것도 하지 않음 | Ghostty 1.2 이전의 옛 키입니다. `true`(`1`·`t`·`T`도 같음)면 그 줄 자리에서 `cursor-color = cell-foreground`·`cursor-text = cell-background`, `selection-foreground = cell-background`·`selection-background = cell-foreground`로 바꿉니다. `false`는 앞에 정한 값도 건드리지 않습니다. 뒤에 오는 새 키가 다시 덮습니다 |
| `bold-is-bright` | `true` / `false` | `false` | Ghostty 기본과 같게 끔 |
| `bold-color` | 색 값, `bright` | 없음 | 굵은 글자의 색(Ghostty 1.2). 색을 주면 굵은 기본 글자색(기본 글자색과 같은 24비트 색 포함)이 그 색이 되고, 나머지 굵은 0~7번 색은 밝은 8~15번 색이 됩니다. `bright`는 색 없이 굵은 0~7번 색만 밝게 올립니다(`bold-is-bright = true`와 같음). 값을 비우면 기본 |
| `faint-opacity` | `0`~`1` | `0.5` | 흐린 글자(SGR 2)의 불투명도(Ghostty 1.2). 1이면 그대로, 0이면 바탕에 묻혀 보이지 않습니다. 범위 밖은 가까운 값으로 묶습니다. 반전·고르기·찾기·최소 명암비로 글자색을 정한 마지막에 그 색에 겁니다(Ghostty처럼) |
| `search-background` / `search-foreground` | 색 값, `cell-foreground`, `cell-background` | `#ffe082` / `#000000` | 찾기에 맞은 칸의 바탕·글자색(지금 고른 곳 말고 나머지). `cell-*`는 그 칸의 글자색·바탕색 |
| `mark1-foreground` `mark1-background` `mark2-foreground` `mark2-background` `mark3-foreground` `mark3-background` | 색 값 | `#000000` / `#98d3cb`, `#000000` / `#f2dcd3`, `#000000` / `#f274bc` | kitty `mark1_foreground`~`mark3_background`의 기본. `toggle_marker`가 칠한 칸의 글자색·바탕색입니다. 고른 칸과 찾기에 맞은 칸이 마커보다 앞섭니다. 테마 파일에도 쓸 수 있습니다 |
| `search-selected-background` / `search-selected-foreground` | 색 값, `cell-foreground`, `cell-background` | `#f2a57e` / `#000000` | 지금 고른 맞은 곳(Enter로 옮겨 다니는 것)의 바탕·글자색 |
| `selection-clear-on-typing` | `true` / `false` | `true` | 글을 치면 고른 영역을 지웁니다(IME 조합을 시작할 때도). 끄면 지우지 않지만 Esc는 지웁니다. 붙여넣기는 이 값과 상관없이 지웁니다 |
| `selection-clear-on-copy` | `true` / `false` | `false` | 복사 명령(단축키·메뉴·`right-click-action`의 복사)으로 복사한 뒤 고른 영역을 지웁니다. `copy-on-select`의 자동 복사는 지우지 않습니다 |
| `custom-shader` | 경로 (여러 번) | (없음) | 화면 위에 돌릴 Shadertoy 꼴 GLSL 셰이더 파일. 적은 순서대로 돌립니다. 앞에 `?`를 붙이면 파일이 없어도 오류가 아닙니다. 상대 경로는 그 줄이 있는 설정 파일의 폴더 기준이고 `~/`를 지원합니다. 빈 값은 목록을 비웁니다. 파일 하나는 1MiB까지이고 UTF-8이 아니면 건너뜁니다. **GPU 길(macOS 기본)에서만 돕니다**. `BT_GPU=0`이나 GPU 길이 맞추지 못하는 설정이면 경고 한 줄을 남기고 쓰지 않습니다. 컴파일에 실패한 셰이더는 로그와 설정 경고(줄 번호 포함)를 남기고 건너뜁니다. 셰이더는 칸(분할)마다 돕니다(Ghostty와 같음): 칸마다 그 칸의 바깥 사각형(여백 포함)을 칸 크기 텍스처로 떼어 `iChannel0`으로 주고, `iResolution`은 그 칸 크기, `iCurrentCursor`·`iPreviousCursor`는 그 칸의 커서(칸 왼쪽 위에서 잰 픽셀), `iFocus`는 그 칸의 초점(창에 초점이 있고 고른 칸), `iTime`·`iTimeFocus`·`iTimeCursorChange`는 그 칸의 첫 프레임부터 센 시간입니다. 탭 줄, 칸 사이 틈, 창 맨 위 비움, 팔레트·알림 띠·확인 막대·검색 막대·스크롤 막대·흐림 같은 덧그림은 셰이더 밖입니다(Ghostty는 그것들이 렌더러 밖의 OS 화면입니다). 셰이더가 덮는 것은 칸의 바탕·여백·글자·kitty 그림입니다. 칸 하나에 탭 줄이 없고 창 맨 위 비움이 없으면 칸이 창 전체라 셰이더 입력 영역이 창 전체입니다. 기본 macOS 창은 제목 막대 밑 비움이 있어 칸 하나여도 그 띠가 셰이더 밖입니다. 칸 수만큼 셰이더 패스가 늘고, 칸 크기 텍스처는 같은 크기의 칸끼리 한 벌을 나눠 씁니다. 셰이더가 하나면 한 벌이 한 장(마지막 패스가 대상의 칸 사각형에 곧바로 그립니다)이고, 둘 이상이면 앞·뒤 두 장입니다. 칸이 창 전체가 아니면 합친 화면을 담는 창 크기 텍스처가 하나 더 듭니다(기본 macOS 창은 칸 하나여도 그렇습니다). 셰이더 소스가 `gl_FragCoord`를 직접 써도 칸 안 좌표를 받습니다. 이 Mac(창 2000×1360px, 셰이더 하나)에서 잰 footprint는 칸 하나 약 121MB, 칸 셋 약 154MB(움직일 때 약 139MB, 179MB)였습니다. 셰이더를 창 전체에 한 번 돌리던 0.44.0보다 칸 하나 약 +13MB, 칸 셋 약 +34MB(움직일 때 +32MB, +50MB)이고, 이 가운데 약 10MB는 셰이더를 건 창이 늘 쓰는 셋째 그림판입니다. 셰이더가 없으면 텍스처는 늘지 않습니다(실험 E20·E21·E22). OSC 4·10·12로 프로그램이 바꾼 색은 셰이더에 넘어가지 않습니다(바탕색 OSC 11은 넘어감). 설정을 다시 읽으면 셰이더도 다시 읽고 시간이 0부터 갑니다. GLSL 오류는 곧바로 경고로 보이고, 파이프라인 만들기는 다른 스레드에서 돌아 창 열기와 설정 다시 읽기를 막지 않습니다. 처음 보는 셰이더는 컴파일이 끝날 때까지(이 Mac에서 0.2초 안팎) 셰이더 없이 그려지고, 끝나면 다음 프레임부터 돕니다. 설정을 다시 읽을 때는 새 컴파일이 끝날 때까지 돌던 셰이더가 계속 돕니다 |
| `custom-shader-animation` | `true` / `false` / `always` | `true` | 셰이더를 움직이는 때. `true`는 초점이 있는 칸만(초점이 없는 칸의 셰이더는 그 칸의 내용이 바뀌거나 초점이 바뀔 때만 다시 그려져 멈춰 보입니다), `false`는 칸 내용이 바뀔 때만 그리고, `always`는 초점과 상관없이 모든 칸이 늘 움직입니다. 셰이더가 하나도 없으면 어느 값이든 움직이지 않습니다. 움직이는 동안은 8ms 간격으로 그리기를 깨웁니다(Ghostty `draw_interval_ms`). 가려진 창은 움직이지 않습니다. 움직이는 동안 가만히 둔 창도 CPU를 조금 씁니다(M2 Pro에서 코어 하나의 약 5%). 다른 값은 경고하고 앞 값을 둡니다 |
| `macos-applescript` | `true` / `false` | `true` | macOS 앱 묶음에서 AppleScript 사전을 씁니다(Ghostty 1.4). 객체는 `application` → `window` → `tab` → `terminal`이고(`id`·`name`·`working directory`·`selected tab`·`focused terminal` 등), 명령은 `new window`, `new tab [in 창]`, `focus 터미널`, `activate window 창`, `select tab 탭`, `input text "글" to 터미널`, `send key "키" [modifiers "shift,control,option,command"] [action press|release] to 터미널`, `split 터미널 direction right|left|down|up`(새 터미널을 돌려줍니다), `close 터미널`, `close tab 탭`, `close window 창`, `perform action "동작" on 터미널`(참·거짓을 돌려줍니다)입니다. `input text`는 붙여넣기와 같은 길이라 괄호 붙여넣기를 켠 프로그램에는 `ESC[200~`…`ESC[201~`로 감싸고, 글 안의 `ESC[201~`는 지웁니다. 괄호 붙여넣기가 꺼져 있는데 여러 줄이면 붙여넣기 보호(`clipboard-paste-protection`)가 확인 막대를 띄우고 스크립트는 오류를 받습니다. 읽기 전용 칸에는 넣지 않습니다. 한 번에 1MiB까지입니다. `send key`의 키 이름은 Ghostty의 `Ghostty.Input.Key` 이름 그대로입니다(`enter`, `tab`, `escape`, `a`, `digit1`, `arrowUp`, `f1`, `numpad5` 등 175개. 대소문자를 가리고 `Enter`·`return`·`arrow_up`은 오류입니다). 사람이 누른 키와 같은 인코더와 키 묶음(keybind)·`key-remap`을 지나므로 kitty 키보드 프로토콜·DECCKM·`macos-option-as-alt`를 그대로 따르고(스크립트의 `option`은 왼쪽 Option입니다), 붙여넣기 보호는 거치지 않습니다. 그래서 `input text "ls"` 다음 `send key "enter"`로 명령이 실행됩니다. 키 묶음에 걸린 키(예: ⌘T)는 묶음이 먹고 그 동작을 합니다(동작은 그 칸을 고른 칸으로 만든 뒤 합니다). `action release`는 프로그램이 kitty 키보드 프로토콜의 이벤트 종류 보고를 켰고 같은 키의 누름을 프로그램에 보냈을 때만 나갑니다. 자판 배열은 미국으로 보고 죽은 키는 쓰지 않습니다(Ghostty는 지금 입력 소스를 씁니다). 읽기 전용 칸과 확인·검색·팔레트·제목 막대가 열린 창에는 보내지 않고 오류를 돌려줍니다. 키 이름·수식 키 오류는 `-10000`(`errAEEventFailed`)과 알 수 없는 이름을 알리는 글입니다(Ghostty는 `-1700`). `split`은 `btctl new --split`과 같은 길입니다. `close`·`close tab`·`close window`는 Ghostty처럼 확인 막대 없이 바로 닫고(실행 중인 프로그램이 묻지 않고 끝납니다) 되살리기 목록에도 넣지 않습니다. 마지막 칸·창을 닫으면 앱이 끝나는지는 `quit-after-last-window-closed`를 따릅니다. 끄면 모든 명령과 객체 조회가 "꺼져 있다"는 오류를 돌려줍니다(설정을 다시 읽으면 바로 따릅니다). 앱 묶음이 아닌 실행(`cargo run`)에는 사전이 없습니다. macOS는 스크립트를 보내는 앱(스크립트 편집기, 터미널의 `osascript` 등)마다 처음에 자동화 허락을 묻고, 허락은 시스템 설정 → 개인정보 보호 및 보안 → 자동화에서 지웁니다. `perform action`은 `keybind`와 같은 동작 글(`new_split:right`, `goto_tab:2`, `toggle_fullscreen`, `text:...` 등)을 키 묶음과 같은 해석기로 읽어 그 칸을 고른 칸으로 만든 뒤 실행하고, 했으면 `true`를 돌려줍니다. 지금 할 수 없는 동작(고른 글이 없는데 `copy_to_clipboard`, 찾는 중이 아닌데 `navigate_search`, 대체 화면의 `clear_screen` 등 키 묶음의 `performable:`과 같은 판단)은 `false`입니다. 모르는 동작·인자가 틀린 동작·`unbind`·`all:` 같은 접두사가 붙은 글은 Ghostty처럼 오류가 아니라 `false`입니다. 키 테이블·키 순서 동작(`activate_key_table`·`deactivate_key_table`·`deactivate_all_key_tables`·`activate_key_table_once`·`end_key_sequence`)은 사람이 치던 키 순서를 건드리므로 스크립트에서는 `false`입니다. 글은 4096바이트까지입니다. `send key`와 같이 읽기 전용 칸(키 묶음 동작도 하지 않습니다)과 확인·검색·팔레트·제목 막대가 열린 창에는 실행하지 않고 오류를 돌려줍니다. `text:`·`csi:`·`esc:`는 붙여넣기 보호 없이 바이트를 칸에 쓰고, `close_*`·`quit`은 사람이 키로 누를 때와 같이 확인 설정(`confirm-close-surface`)을 따라 막대를 띄울 수 있습니다(스크립트는 `true`를 받고 막대는 사용자가 답합니다). `send mouse button 단추 [action press|release] [modifiers "shift,control,option,command"] to 터미널`(단추는 `left button`·`right button`·`middle button`), `send mouse position x X y Y [modifiers "..."] to 터미널`, `send mouse scroll x X y Y [precision true|false] [momentum none|began|changed|ended|cancelled|may begin|stationary] to 터미널`은 결과가 없습니다. 위치는 그 칸 왼쪽 위에서 잰 점 좌표이고 화면 배율을 곱한 픽셀로 바뀌며, 칸 밖 값은 칸 안으로 잘립니다. 위치를 한 번도 보내지 않았으면 칸 왼쪽 위 (0, 0)입니다(Ghostty 사전은 이 값을 "픽셀"이라 적지만 코어가 배율을 곱합니다). 앞 위치에서 가로·세로 모두 1픽셀 미만으로 움직인 위치는 움직임으로 치지 않습니다(Ghostty와 같음). 사람의 마우스와 같은 처리를 지나므로 프로그램이 마우스 보고를 켰으면 `ESC[<...M` 같은 사람의 마우스와 같은 바이트가 가고(스크립트의 `shift`는 `mouse-shift-capture`를 따릅니다), 켜지 않았으면 왼쪽 단추로 글을 고르고(한 번·두 번·세 번 누르기와 끌기, 사각 고르기는 `option`), 놓을 때 `copy-on-select`와 `cursor-click-to-move`를 하며, `command`를 누른 채 링크 위를 누르면 링크를 엽니다. 오른쪽 단추는 `right-click-action`이 `copy`나 `copy-or-paste`(고른 글이 있을 때)면 복사합니다. 휠은 마우스 보고 중이면 단추 4·5(세로)·6·7(가로), 대체 화면이면 화살표, 아니면 스크롤백이고, 한 번에 사람처럼 최대 10번까지 보냅니다. 스크롤 값은 Ghostty처럼 `precision true`면 픽셀(`mouse-scroll-multiplier`의 `precision` 배율), 아니면 눈금 수(`discrete` 배율, macOS는 크기를 1 이상으로 올립니다)이고 `momentum`은 Ghostty 코어가 읽지 않아 읽고 버립니다. 마우스 상태(위치·누름 기록·눌린 단추·고르는 중·휠 누적)는 칸마다 스크립트용을 따로 두어 사람이 마우스로 하던 일(누름 횟수, 고르는 중, 포인터)과 섞이지 않습니다. 창 장식(제목 막대·탭 줄·칸 끌기 손잡이·스크롤 막대 띠)과 다른 칸을 눌러 고르는 삼키기는 지나지 않고 대상 칸으로 바로 갑니다. 클립보드를 읽는 동작(가운데 단추 붙여넣기, `right-click-action = paste`, `copy-or-paste`의 붙여넣기 쪽)과 메뉴(오른쪽 단추 메뉴, Ctrl-누르기 메뉴)는 스크립트에는 하지 않고 오류도 내지 않습니다. 읽기 전용 칸과 확인·검색·팔레트·제목 막대가 열린 창에는 오류를 돌려줍니다. 단추·수식 키 이름이 틀렸거나 좌표·스크롤 값이 유한하지 않으면(NaN, 무한) 오류입니다. `new surface configuration [from 레코드]`는 `surface configuration` 레코드(`font size`·`initial working directory`·`command`·`initial input`·`wait after command`·`environment variables`)를 돌려주고(정하지 않은 값은 글자 크기 0, 빈 글, `false`, 빈 목록), `new window`·`new tab`·`split`은 `with configuration 레코드`로 만들 새 칸 하나에만 값을 덮어씁니다(설정 파일의 값은 바꾸지 않고 다음 칸에 남지도 않으며 `btctl` 소켓 규약은 그대로입니다). `command`는 설정 `command`처럼 `/bin/sh -c "exec 명령"`으로 띄우고(문장이 여럿이면 `/bin/sh -c 'a; b'`로 감쌉니다) `wait-after-command`도 함께 켜며, 설정 `command`·`initial-command`보다 이깁니다. `initial working directory`는 절대 경로이면서 실제 폴더일 때만 쓰고 아니면 무시합니다(오류가 아닙니다). `environment variables`(`"KEY=VALUE"` 목록)는 설정 `env` 위에 덮어씁니다. `initial input`은 그 칸의 `input` 목록을 그 글 하나로 바꾸고 바이트 그대로 보냅니다(`\n` 같은 이스케이프를 풀지 않으므로 줄바꿈을 보내려면 실제 줄바꿈 문자를 넣습니다). `font size`는 그 칸에만 적용하고(0은 정하지 않음, 6~72로 잘라 씁니다. `window-inherit-font-size`보다 이기고, 켜져 있으면 그 칸에서 연 다음 새 탭이 이 크기를 이어받습니다), `wait after command`는 끝나도 칸을 남깁니다. 값의 형이 틀리거나, 글자 크기가 유한하지 않거나 음수이거나, 환경 변수 항목에 `=`가 없거나 키가 비었거나 NUL이 있거나(Ghostty는 `=`가 없을 때만 오류입니다), `command`·폴더에 NUL이 있으면 창이나 칸을 만들기 전에 오류입니다. 모르는 키는 무시하고 빈 글은 "정하지 않음"입니다. 크기 상한은 복사하기 전에 보며 `command`·폴더·환경 변수 한 항목은 각 64KiB, `initial input`은 1MiB, 환경 변수는 256개입니다. 값(명령·폴더·처음 입력·환경 변수)은 로그에 남기지 않고 길이와 개수만 남깁니다. `tab`과 `terminal`의 `name override`(`GTno`, 읽기·쓰기)는 덮어쓴 제목입니다: 읽으면 덮어쓴 제목(없으면 빈 글)이고 쓰면 덮어쓰며 빈 글을 쓰면 지웁니다. 탭은 `set_tab_title`, 칸은 `set_surface_title`과 같은 상태라 사람이 정한 제목과 섞입니다. 쓰는 글은 믿지 않는 글이라 프로그램이 정한 제목과 같이 제어 문자를 공백으로 바꾸고 200자로 자르며, 4096바이트를 넘으면 복사하기 전에 오류입니다. 값은 로그에 남기지 않습니다. 읽기 전용 칸에도 쓸 수 있고(PTY에 쓰지 않습니다), 사라진 탭·칸에 쓰면 오류입니다. `terminal`의 `pid`(전경 프로세스, 모르면 0)와 `tty`(PTY 장치 경로, 모르면 빈 글)는 읽기 전용입니다. `name override`는 `surface configuration` 레코드에 없고 `tab`·`terminal`의 속성입니다 |
| `macos-auto-secure-input` | `true` / `false` | `true` | macOS에서 암호 입력을 알아채면(PTY의 termios가 줄 단위 입력이고 되울림이 꺼짐, 200ms마다 살핌) 그 칸이 초점일 때 보안 키보드 입력을 켭니다. 앱이 뒤로 가면 끄고 앞으로 오면 다시 켭니다. 끄면 칸 단위로는 켜지 않고 `toggle_secure_input`도 아무 일이 없습니다. 자물쇠 커서는 이 값과 상관없이 그려집니다. ssh 너머의 암호는 알아채지 못합니다(Ghostty도 같음). 앱 메뉴 `보안 키보드 입력`(앱 전체로 켬, 다음 실행에도 남음)은 이 값과 상관없습니다. macOS 밖에서는 자물쇠 커서만 있습니다 |
| `macos-secure-input-indication` | `true` / `false` | `true` | 보안 입력이 켜져 있는 동안 창 오른쪽 위에 자물쇠 표시를 그립니다(누르면 설명이 뜨는 것은 없음) |
| `cursor-style` | `block` `bar` `underline` `block_hollow` | `block` | 프로그램이 바꾸면 그쪽이 이깁니다. 암호 입력 중에는 자물쇠입니다 |
| `cursor-style-blink` | `true` / `false` | 끔 | 0.6초마다 깜빡입니다. 프로그램이 DECSCUSR(`ESC[1 q` 등)로 바꾸면 그쪽을 따르고, 키를 치는 동안과 창을 보지 않을 때는 깜빡이지 않습니다. 깜빡이는 글자(SGR 5·6)도 같은 박자로 숨었다 보이며(kitty처럼), 이 값이 꺼져 있어도 글자는 깜빡입니다 |
| `window-padding-x` / `window-padding-y` | `2` 또는 `왼,오른`(`위,아래`) | 가로 `10`, 세로 `8` | 포인트. Ghostty 기본은 둘 다 `2`라 달라집니다. 적은 값(`0` 포함)은 그대로 따르고, 예전 모양은 `2`·`2`입니다 |
| `window-padding-balance` | `false` `true` `equal` | `true` | 칸의 크기가 글자 칸 크기로 나누어떨어지지 않아 남는 자리를 네 변에 나눕니다(끄면 오른쪽·아래에 몰림). Ghostty 기본은 `false`라 달라집니다. `true`는 Ghostty처럼 위 여백을 (왼쪽 + 오른쪽 여백 + 칸 너비) / 2까지로 묶고 넘는 것은 아래로 보내고, `equal`(Ghostty 1.4)은 위아래를 똑같이 나눕니다. 나눌 때는 `window-padding-x`·`-y`까지 합친 남는 자리를 반씩 나누므로 두 값이 좌우·위아래로 다르면 그 차이는 남지 않습니다(Ghostty와 같음) |
| `window-padding-color` | `background` `extend` `extend-always` | `background` | 여백 색. `extend`는 가장 가까운 칸의 바탕색으로 늘이되, 주 화면에서 가장 가까운 줄에 기본 바탕색 칸·프롬프트·powerline 꼭 맞춤 글자가 있으면 위아래로는 늘이지 않습니다(Ghostty와 같은 규칙). `extend-always`는 따지지 않고 늘입니다 |
| `window-width` / `window-height` | 셀 수 | 없음 | 둘 다 있을 때 처음 창 크기. 격자의 칸·줄 수이고, 제목 막대 아래 비움·탭 줄·`window-padding-*`은 따로 더합니다(Ghostty와 같음) |
| `maximize` | `true` `false` | `false` | 새 창을 최대화로 띄웁니다(Ghostty처럼 첫 창만이 아니라 새 창 모두. 탭·분할·퀵 터미널 창은 해당 없음). 창 상태 복원으로 되살린 창은 복원한 크기가 이깁니다 |
| `fullscreen` | `true` `false` `non-native` `non-native-visible-menu` `non-native-padded-notch` | `false` | 새 창을 전체 화면으로 띄웁니다. `maximize`와 같이 켜면 전체 화면이 이깁니다. `non-native*` 값은 전체 화면을 켜면서 `macos-non-native-fullscreen`을 그 값으로 정합니다. 퀵 터미널 창과 되살린 창에는 적용하지 않습니다 |
| `macos-non-native-fullscreen` | `false` `true` `visible-menu` `padded-notch` | `false` | macOS에서 전체 화면을 새 Space 없이 합니다(winit simple fullscreen). 켜면 `toggle_fullscreen`과 `fullscreen`이 이 방식을 씁니다. 메뉴 막대와 Dock은 마우스를 대면 나타나는 자동 숨김입니다. `visible-menu`와 `padded-notch`는 `true`와 구분하지 못합니다(메뉴 막대를 늘 보이게 하거나 노치를 피하는 일은 안전한 API만으로는 못 합니다). 이미 전체 화면인 창은 끌 때까지 들어간 방식을 따릅니다. macOS 밖에서는 하는 일이 없습니다 |
| `window-step-resize` | `true` `false` | `false` | 창 크기를 칸 크기 단위로 바꿉니다(`NSWindow` 내용 크기 증분). 끌어서 바꿀 때만 적용되고 여백·탭 줄 높이는 단위에 넣지 않아 끝 칸이 조금 어긋날 수 있습니다. 글꼴 크기를 바꾸면 다음 크기 변경 때 새 칸 크기로 맞춥니다 |
| `macos-window-buttons` | `visible` `hidden` | `visible` | 제목 막대의 닫기·최소화·확대 단추를 숨깁니다. 새 창부터 적용합니다(퀵 터미널 창은 테두리가 없어 해당 없음) |
| `window-decoration` | `auto` `client` `server` `none` `true` `false` | `auto` | `none`(또는 `false`)이면 제목 막대·테두리 없는 창을 만들고, 켜 둔 창도 설정을 다시 읽을 때 바뀝니다(퀵 터미널 창은 늘 테두리가 없음). `auto`·`client`·`server`(`true`)는 모두 기본 꾸밈입니다. 제목 막대만 감추고 틀은 두려면 `macos-titlebar-style = hidden`을 씁니다 |
| `macos-titlebar-style` | `native` `transparent` `tabs` `hidden` | `transparent` | `native`는 보통 제목 막대, `transparent`는 제목 막대가 투명해 바탕색이 비치고 탭 줄·격자는 그 밑에서 시작합니다. `tabs`는 Kkaebi가 탭 막대를 직접 그리므로 `transparent`와 같습니다(Ghostty의 제목 막대 속 탭 막대는 아님). `hidden`은 둥근 틀은 두고 제목 막대와 신호등 단추를 감춥니다(창 끌기는 되지 않을 수 있음). 새 창부터 적용합니다. 제목 막대 높이는 28pt로 가정한 재지 않은 값입니다 |
| `macos-window-shadow` | `true` `false` | `true` | macOS 창 그림자. 설정을 다시 읽을 때 열린 창에도 적용합니다 |
| `window-theme` | `auto` `system` `light` `dark` `ghostty` | `auto` | 창(제목 막대·신호등 단추)의 밝음·어두움. `auto`는 바탕색 밝기로 정하되(macOS에서는 `transparent`·`tabs`일 때만) `theme = light:…,dark:…`이면 `system`과 같습니다. `ghostty`는 Linux 전용 값이라 `auto`처럼 봅니다. `system`이거나 `light:…,dark:…`와 함께인 `auto`는 시스템 모양을 따라 바뀝니다. `light`·`dark`(또는 `set_window_theme`)로 고정한 창은 시스템 모양을 따르지 않으므로 그때는 색 테마도 다시 고르지 않습니다 |
| `macos-titlebar-proxy-icon` | `visible` `hidden` | `visible` | 제목 막대의 폴더 아이콘(그 칸의 작업 폴더, 셸 통합이 OSC 7로 알린 값). 초점 칸이 바뀌거나 작업 폴더가 바뀌면 따라가고, 작업 폴더를 모르면 없앱니다. 호스트가 이 컴퓨터가 아닌 OSC 7(ssh 안의 셸)은 받지 않으므로 마지막 로컬 폴더가 남습니다(Ghostty와 같음). `hidden`이면 늘 없앱니다. 아이콘은 제목이 보이는 제목 막대에서만 보입니다: `macos-titlebar-style = hidden`·`window-decoration = none`에서는 보이지 않습니다(실제 창에서 보지 않았음) |
| `macos-dock-drop-behavior` | `new-tab` `new-window` | `new-tab` | Dock 아이콘(과 Finder의 "다음으로 열기")에 놓은 폴더·파일을 여는 곳. `new-tab`은 지금 창의 새 탭(창이 없으면 새 창), `new-window`는 늘 새 창. 폴더는 그 폴더에서 새 칸을 엽니다. **파일은 창 위쪽 확인 막대에서 `y`를 눌러야 실행합니다**(↩은 허용이 아닙니다). 허용하면 부모 폴더에서 새 칸을 열어 작은따옴표로 감싼 경로와 `; exit`를 셸에 치고, 끝나도 칸을 남깁니다. 경로에 셸에 안전하게 넘길 수 없는 글자(허용: 글자·숫자(한글·일본어 이름 포함)·빈칸(U+0020)·`/ . _ - + , @ % : = ( ) [ ] # ~` 밖. 예: `it's.sh`, `a&b.sh`, `$`·`!`·`\`가 든 이름)가 하나라도 있으면 열지 않고 알립니다(sh·bash·zsh·fish·tcsh·nushell 어디서나 따옴표 안의 글이 그대로가 되게 하려는 것). 앱 묶음(`scripts/bundle-macos.sh`)의 Info.plist 문서 유형이 있어야 Dock이 받습니다. 옛 값 `window`는 `new-window`로 읽습니다 |
| `macos-hidden` | `never` `always` | `never` | `always`면 Dock과 앱 전환기에서 앱을 숨깁니다(`NSApplication` 활성화 정책 Accessory). 다시 읽으면 바로 적용합니다. 메뉴 막대는 앱이 앞에 있을 때만 보입니다 |
| `window-subtitle` | `false` `working-directory` | `false` | 받기만 합니다. Ghostty에서도 GTK 전용 키이고, macOS의 창 부제목은 winit이 노출하지 않아 safe로 정할 수 없습니다 |
| `window-titlebar-background` `window-titlebar-foreground` | 색 | (없음) | 받기만 합니다. Ghostty에서도 GTK 앱 런타임 전용이고, macOS 제목 막대 색은 winit·objc2의 safe 함수로 정할 수 없습니다 |
| `window-position-x` / `window-position-y` | 정수(점) | 없음 | 첫 창의 자리. 주 화면의 보이는 영역(macOS는 메뉴 막대 아래) 왼쪽 위에서 잰 값이고, 둘 다 있어야 쓰며 하나만 있으면 무시합니다(Ghostty와 같음). 창 상태 복원으로 되살린 창은 복원한 자리가 이깁니다 |
| `macos-option-as-alt` | `true` `false` `left` `right` | `false` | Ghostty 기본과 같게 끔. Option이 만든 글자(`å`)를 Alt 글자(ESC 앞붙이기)로 바꿀지 정합니다. 방향 키·Enter·Backspace·F 키 같은 이름 키와 Ctrl 조합에서는 이 설정과 상관없이 Option도 Alt 수식 키로 보냅니다(Option+Left는 `ESC[1;3D`, Ctrl+Option+c는 `ESC 0x03`). `left`·`right`는 그쪽 Option일 때만 Alt로 셉니다(글자 앞 ESC, modifyOtherKeys 2의 Alt 수식, kitty 연결 글자 모두. 양쪽 Option을 함께 누르면 오른쪽으로 봅니다). Alt 글자 앞에 ESC를 붙일지는 프로그램이 DEC 모드 1036(기본 켬, `ESC[?1036l`로 끔)으로 정하고, kitty 키보드 프로토콜이 켜져 있으면 1036을 무시합니다 |
| `key-remap` | `from=to` (예 `ctrl=super`, `left_alt=right_ctrl`), 여러 번 | 없음 | 앱 안에서만 수정 키를 바꿉니다. 이름은 `shift` `ctrl`/`control` `alt`/`option` `super`/`cmd`/`command`, 앞에 `left_`·`right_`를 붙이면 그쪽만입니다(좌우 없는 이름은 양쪽). 키 묶음 판단과 PTY로 보내는 인코딩이 모두 바뀐 키를 씁니다. 한 방향이고 이어서 바뀌지 않습니다(`ctrl=super`, `alt=ctrl`이면 Alt는 Ctrl이 될 뿐 Super가 아닙니다). 키보드 배치와 OS가 만드는 글자는 그대로라 `option+a`가 `å`를 만드는 것은 달라지지 않습니다. 메뉴 막대의 Cmd 단축키는 macOS가 먼저 처리해 바뀌지 않습니다. 좌우는 macOS의 winit이 장치별 비트로 알려 주는 것을 씁니다(그 밖의 OS는 좌우를 모르면 왼쪽으로 봅니다). 빈 값은 지금까지 쌓은 것을 지웁니다. `option-as-alt`는 진짜 Option 키에만 걸리고, 바꾸기로 생긴 Alt는 늘 Alt입니다 |
| `macos-icon` | `official` `custom` `custom-style`, 내장 이름(`blueprint` `chalkboard` `microchip` `glass` `holographic` `paper` `retro` `xray`) | `official` | `custom`이면 `macos-custom-icon`의 그림으로, 내장 이름이면 Kkaebi 아이콘의 색 변형으로 바꿉니다([여덟 장](images/icon-variants.png): 청사진·칠판·마이크로칩·유리·홀로그램·종이·레트로·엑스레이). 이름은 Ghostty와 같지만 그림은 Ghostty의 것이 아니라 우리 아이콘을 다른 색으로 그린 것입니다(`scripts/make-icon.swift`). `custom-style`은 그 그림 틀이 없어 받기만 합니다. `NSApplication.setApplicationIconImage`가 objc2에서 `unsafe`라 쓰지 못해 Dock 아이콘(`NSDockTile`)에만 올립니다. Cmd-Tab과 Finder의 아이콘은 그대로입니다. 내장 이름은 실제 Dock에서 `paper`·`blueprint`로 바뀌는 것을 확인했고(Dock 띠의 변형 바탕색 픽셀 수, 한 번씩), `custom`은 실제 Dock에서 아직 확인하지 않았습니다 |
| `macos-custom-icon` | 그림 파일 경로(png·jpeg·icns) | 없음 | `macos-icon = custom`일 때 쓸 그림. `~/`는 홈, 상대 경로는 설정 파일이 있는 폴더 기준입니다(Ghostty의 `~/.config/ghostty/Ghostty.icns` 기본값은 없습니다). 읽지 못하면 로그에 경고하고 아이콘을 그대로 둡니다. 빈 값은 지움 |
| `scrollback-limit-bytes` | 바이트, `unlimited` | 1000만 | Ghostty 1.4 이름. VT 엔진은 줄 수 상한만 있어 1000바이트를 한 줄로 쳐서 줄 수로 바꿉니다(1000만이면 1만 줄, 100줄 이상). 실제 메모리는 이보다 큽니다. 줄 하나는 글자 수와 관계없이 창 폭만큼 칸을 쥐어(칸 하나 24바이트) 124칸 창에서 약 3.2KB, 60칸 창에서 약 1.6KB였고, 기본 1만 줄을 채우면 칸마다 약 32MB가 늘었습니다(실험 E17). 스크롤백은 칸마다 따로 듭니다. 옛 이름 `scrollback-limit`도 같은 뜻으로 받습니다. Ghostty 1.4.0(2026-10-27에 나옴)의 기본 50MB는 스크롤백 압축(`scrollback-compression`, 기본 켬)을 전제로 하고 Kkaebi에는 압축이 없어 10MB(1.3의 기본)를 둡니다 |
| `scrollback-limit-lines` | 줄 수, `unlimited` | `unlimited` | Ghostty 1.4 값. 바이트 상한과 둘 다 있으면 먼저 닿는 쪽(작은 쪽)이 이깁니다. 둘 다 `unlimited`여도 100만 줄에서 멈춥니다 |
| `scrollback-lines` | 줄 수 | | Kkaebi 옛 키. 정확히 그 줄 수로 두고 바이트 상한은 풉니다(뒤에 쓴 `scrollback-limit-*`가 이김) |
| `copy-on-select` | `none` `primary` `clipboard` `both`(`false`는 `none`, `true`는 macOS·Linux·FreeBSD에서 `primary`, 그 밖에서 `clipboard`) | `primary`(macOS·Linux), 그 밖 `none` | 고르기를 마칠 때 자동 복사. `primary`는 선택 클립보드만, `clipboard`는 시스템 클립보드만, `both`는 둘 다입니다. 고른 칸이 암호 입력 중이거나 보안 입력이 켜져 있으면 자동 복사는 시스템 클립보드에 쓰지 않습니다(⌘C는 그대로). macOS에서 선택 클립보드는 이름 붙은 pasteboard `com.dj258255.kkaebi.selection`에 담겨(Ghostty는 `com.mitchellh.ghostty.selection`) 창·탭·칸과 다른 Kkaebi 프로세스가 나눠 씁니다(쓰기에 실패하면 앱 안 저장소에만 남습니다). 시스템 일반 클립보드는 건드리지 않습니다. ⌘⇧V는 이 앱에서 고른 뒤 다른 Kkaebi가 새로 골랐으면 그 글을, 아니면 이 앱에서 고른 글을 붙입니다. 암호 입력 중인 칸에서 고른 글이나 보안 입력이 켜져 있을 때 고른 글은 앱 안 저장소에만 두고, 앱이 끝날 때 pasteboard를 비웁니다. 앱 묶음이 아닌 실행에서도 같습니다. 다른 플랫폼은 앱 안 저장소입니다. `paste_from_selection`(⌘⇧V)이 읽고 시스템 클립보드(⌘V)는 그대로입니다. 전처럼 고르면 시스템 클립보드로 가게 하려면 `copy-on-select = clipboard`. Ghostty 1.3은 `true`(선택 클립보드), 1.4.0은 macOS 기본 `none`, main은 `primary`이고 Kkaebi는 main을 따릅니다 |
| `clipboard-trim-trailing-spaces` | `true` / `false` | `true` | 복사하는 글(⌘C·`copy_to_clipboard`·고르면 복사)의 줄 끝 공백과 탭을 지웁니다. 줄 가운데 공백은 그대로이고, 프로그램이 OSC 52로 쓰는 글에는 적용하지 않습니다. `false`면 직접 친 줄 끝 공백이 남습니다(지우기·커서 이동으로 빈 칸은 남지 않습니다). `write_*_file`은 Ghostty처럼 이 설정과 상관없이 줄 끝 공백을 남깁니다 |
| `right-click-action` | `context-menu` `paste` `copy` `copy-or-paste` `ignore` | `context-menu` | 오른쪽 클릭 동작. `copy-or-paste`는 고른 글이 있으면 복사, 없으면 붙여넣기(붙여넣기 보호를 거칩니다). `context-menu`(macOS)는 누른 자리를 Ghostty처럼 고르고(이미 고른 영역 안이면 그대로, 링크 위면 링크, 아니면 단어; `copy-on-select`가 켜져 있으면 복사) 메뉴를 띄웁니다. 메뉴 항목: 복사(고른 글이 있을 때), 붙여넣기(붙여넣기 보호를 거침), 오른쪽·왼쪽·아래·위로 나누기, 나눈 칸 닫기, 터미널 초기화, 읽기 전용(체크), 탭 제목 바꾸기, 터미널 제목 바꾸기(Ghostty의 터미널 검사기는 없어 뺌). Ctrl+왼쪽 클릭(macOS)은 칸의 프로그램이 마우스 모드를 켜지 않았으면 이 키의 동작을 한 뒤 메뉴를 띄웁니다(Ghostty처럼 `context-menu`가 아니어도). 켰으면 Shift를 눌러도 메뉴 없이 보통 왼쪽 클릭입니다. 마우스 보고 모드의 프로그램에는 이 키와 상관없이 오른쪽 클릭을 보냅니다 |
| `mouse-reporting` | `true` / `false` | `true` | 끄면 프로그램이 마우스 보고를 켜도 클릭·움직임·휠을 보내지 않고 고르기·스크롤이 받습니다. 프로그램이 켜는 모드: 이벤트 `?9`(X10)·`?1000`·`?1002`·`?1003`, 형식 `?1005`(UTF-8)·`?1006`(SGR)·`?1015`(urxvt)·`?1016`(SGR 픽셀, 격자 원점에서 잰 실제 픽셀). 형식은 마지막에 켠 것 하나만 쓰고 어느 것을 끄든 X10 형식으로 돌아갑니다(Ghostty와 같음). 뒤로·앞으로 단추는 코드 128·129, 가로 휠은 66·67로 보냅니다 |
| `mouse-shift-capture` | `false` `true` `always` `never` | `false` | Shift를 누른 클릭을 마우스 보고 프로그램이 받을지 정합니다. `false`는 기본으로 고르기가, `true`는 기본으로 프로그램이 받고, 프로그램이 XTSHIFTESCAPE(`CSI > 1 s`는 보고로, `CSI > 0 s`·`CSI > s`는 고르기로)로 정하면 그 값을 따릅니다(Ghostty와 같음, RIS가 프로그램이 정한 값을 지웁니다). `never`는 `false`와 같지만 프로그램이 못 바꾸고, `always`는 `true`와 같지만 프로그램이 못 바꿉니다. 늘 Shift로 고르려면 `never`로 두십시오 |
| `middle-click-action` | `primary-paste` `clipboard-paste` `ignore` | `primary-paste` | 가운데 클릭 동작. `primary-paste`는 macOS에서 Ghostty처럼 하는 일이 없습니다(선택 클립보드는 ⌘⇧V로 붙여넣습니다). `clipboard-paste`는 시스템 클립보드를 붙여넣습니다(붙여넣기 보호를 거칩니다). 마우스 보고 모드의 프로그램에는 이 키와 상관없이 클릭을 보냅니다 |
| `click-repeat-interval` | 밀리초(정수) | `0` | 두 번·세 번 누르기로 치는 간격. `0`이면 macOS는 OS 설정(`NSEvent.doubleClickInterval`), 그 밖에는 500ms |
| `window-vsync` | `true` `false` | `true` | GPU 길로 그리는 창을 화면 갱신에 맞춰 올릴지 정합니다(Ghostty와 같음, macOS 전용). `true`는 화면 갱신에 맞춰 그려 찢어짐이 적지만 입력 지연이 늘 수 있습니다. `false`는 맞추지 않고 가능한 한 자주 그려 지연이 줄 수 있지만 화면이 찢어질 수 있고, 부하가 크면 CPU·전력을 더 씁니다. Ghostty는 macOS 14.4 이상에서 맞추지 않은 그리기가 커널 패닉을 낼 수 있고 DisplayLink를 쓰는 외부 화면에서 느려질 수 있다고 적어 기본을 `true`로 둡니다. Kkaebi에서 `false`는 GPU 길 창의 올리기 방식을 `Immediate`로 바꿉니다. 프레임 미룸은 `true`일 때와 같이 켜 둡니다(끄면 출력이 끝난 뒤 마지막 화면이 화면에 붙지 않고 멈췄습니다). 화면이 `Immediate`를 주지 않으면 경고하고 `true`처럼 동작합니다. 설정을 다시 읽어도 이미 열린 창은 그대로이고 새로 여는 창부터 바뀝니다. CPU 길 창에는 영향이 없습니다. Apple M2 Pro 내장 120Hz 화면에서 잰 값(세 쌍, 미룸을 껐던 때): `seq 1 300000`이 0.57~0.93초에서 0.39~0.43초로 빨라졌지만, 출력 중 그림판을 얻느라 프레임마다 약 15ms씩 메인 스레드가 막혔습니다(`true`는 0.03ms 안팎). 미룸을 켠 0.47부터는 `false`도 `seq 1 300000`이 0.56~0.58초로 `true`(0.56~0.57초)와 같고 메인 스레드 막힘도 없어, 남은 차이는 올릴 때 화면 갱신을 기다리지 않는다(찢어질 수 있다)는 것뿐입니다(실험 E23). 키를 친 뒤 보이기까지의 지연은 재지 않았습니다 |
| `drag-handle` | `always` `auto` `never` | `auto` | 분할 칸을 마우스로 끌어 다시 배치하는 손잡이입니다(Ghostty 1.4와 같은 이름). 손잡이는 칸 위쪽 가운데의 점 셋(`…`)입니다. 손잡이를 누른 채 다른 칸 위로 끌면 그 칸에서 가장 가까운 변(위·아래·왼·오른쪽)의 절반이 강조색(커서 색)으로 덮여 놓을 자리를 미리 보이고, 놓으면 끌던 칸을 떼어 그 칸의 그쪽으로 반반 나눠 붙입니다. Esc나 칸 밖(경계선·탭 줄)·자기 자신 위에서 놓으면 취소입니다. 옮긴 뒤에는 옮긴 칸을 고릅니다. `always`는 칸이 하나여도 점이 늘 보입니다. `auto`는 칸이 둘 이상이고 마우스가 칸 위쪽 띠(칸 높이의 20%, 최소 손잡이 높이)에 있을 때 보입니다. Ghostty macOS는 칸이 하나여도 보이지만(끌어서 새 창을 만듦) Kkaebi에는 그 기능이 없어 숨깁니다. 입력 중 마우스 숨김(`mouse-hide-while-typing`)으로 포인터가 숨은 동안에도 숨깁니다(Ghostty와 같음). `never`는 끕니다. 칸이 하나이거나 칸 하나를 크게 보는 중이면 누르는 것은 손잡이가 아니라 평소처럼 칸이 받습니다. 손잡이를 누른 것은 마우스 보고 모드의 프로그램에도 보내지 않고 글도 고르지 않습니다. 손잡이 위에서는 포인터가 잡는 손이 됩니다. 점의 크기와 자리, 띠 높이는 Ghostty macOS 소스(`SurfaceGrabHandle.swift`)의 글을 따랐고 Ghostty 창과 나란히 놓고 비교하지는 않았습니다. 다른 창·탭으로 끌기와 끌어서 새 창 만들기는 없습니다 |
| `window-inherit-working-directory` / `tab-inherit-working-directory` / `split-inherit-working-directory` | `true` `false` | `true` | 새 창·탭·분할이 고른 칸의 작업 폴더를 이어받습니다(Ghostty와 같음). 켜져 있으면 `working-directory`보다 앞서고, 끄면 `working-directory`를 씁니다. 이어받을 폴더를 알 수 없으면 `working-directory`입니다. 셸 통합이 OSC 7(`file://`, `kitty-shell-cwd://`)로 알린 폴더가 먼저이고, 알린 적이 없으면 칸 프로세스의 현재 폴더를 씁니다. 셸이 빈 OSC 7을 보내 폴더를 지웠으면 프로세스 폴더 대신 `working-directory`입니다. `working-directory`가 `home`·경로여도 이어받습니다 |
| `window-inherit-font-size` | `true` `false` | `true` | 글자 크기는 칸(surface)마다 따로입니다(Ghostty와 같음). 새 창·새 탭이 고른 칸(⌘+/⌘-/⌘0으로 바꾼 값 그대로)의 글자 크기로 열립니다. `false`면 새 창·새 탭은 `font-size`로 엽니다. 분할은 이 설정과 상관없이 늘 고른 칸의 크기를 물려받습니다. 지금 창이 없으면(마지막 창을 닫고 앱이 남은 상태에서 btctl로 연 창) 마지막으로 보던 창에서 고른 칸의 크기이고, 그것도 없으면 `font-size`입니다. 퀵 터미널 창은 늘 `font-size`로 엽니다. 탭을 새 창으로 떼어 내면(`move_tab_to_new_window`) 칸들이 보던 크기 그대로입니다. 크기가 같은 칸은 글꼴 묶음을 나눠 씁니다. 창 덧그림(탭 줄·알림 띠·확인 막대·찾기 막대·팔레트·크기 표시 글)과 `window-step-resize`·`window-width`·`window-height`는 칸이 아니라 창의 기준 크기를 씁니다: 그 창에서 가장 최근에 ⌘+/⌘-/⌘0/`set_font_size`로 바꾼 크기이고, 처음에는 새 창의 크기입니다(칸 사이로 초점을 옮겨도 탭 줄이 흔들리지 않게 고른 칸을 따르지 않습니다). 한계: `window-save-state`는 칸마다의 글자 크기를 적지 않아 되살린 칸은 모두 `font-size`로 엽니다. 칸마다 다른 크기를 실제 창에서 만들어 눈으로 확인하는 것은 이 항목을 쓴 시점에 하지 않았습니다 |
| `window-new-tab-position` | `current` `end` | `current` | 새 탭을 둘 자리. `current`는 지금 탭 바로 뒤, `end`는 맨 끝. |
| `window-show-tab-bar` | `auto` `always` `never` | `auto` | 탭 막대를 언제 보일지. `auto`는 탭이 둘 이상일 때만, `always`는 하나여도, `never`는 안 보임(탭은 키·팔레트로 다룸). 막대가 없는 동안 진행 막대는 칸 맨 위에 그립니다 |
| `tab-bar-style` | `default` `fade` `slant` `separator` `powerline` `hidden` | `default` | 탭 줄 모양(kitty `tab_bar_style`). `default`는 지금 모양입니다. `fade`는 탭 가장자리가 막대 바탕으로 번지고, `slant`는 파일철 탭처럼 위쪽 모서리가 기울고, `separator`는 탭 사이에 `tab-separator` 글자, `powerline`은 파워라인 기호로 이어진 한 줄입니다. `hidden`은 `window-show-tab-bar = never`와 같게 탭 줄을 없앱니다(탭은 키·팔레트로 다룸). kitty의 `custom`(파이썬 모듈)은 받지 않습니다. `default` 말고는 탭 하나의 폭이 24칸을 넘지 않고 모자라면 `tab-bar-align`대로 모입니다 |
| `tab-powerline-style` | `angled` `slanted` `round` | `angled` | `powerline`일 때 탭 끝 기호. 글꼴에 파워라인 기호가 없어도 직접 그립니다 |
| `tab-separator` | 글 | `" ┇"` | `separator`일 때 탭 사이 구분 글자(kitty `tab_separator`). 앞뒤 공백은 빼고 한 칸 폭으로 그리며 따옴표로 감쌀 수 있습니다 |
| `tab-fade` | 0~1 숫자 목록 | `0.25 0.5 0.75 1` | `fade`일 때 탭 가장자리 칸마다 탭 색을 몇 % 섞을지. 개수만큼 칸이 번집니다 |
| `tab-bar-align` | `left` `center` `right` (`start` `end`도) | `left` | `default` 말고 탭이 줄을 다 채우지 못할 때의 놓는 쪽. 세로 탭 줄(`tab-bar-edge = left`·`right`)에서는 모든 모양에서 쌓인 탭 묶음이 위(`left`)·가운데·아래(`right`)에 놓입니다 |
| `tab-bar-edge` | `top` `bottom` `left` `right` | `top` | 탭 줄을 칸 격자의 위·아래·왼쪽·오른쪽에 둡니다(kitty `tab_bar_edge`. kitty의 기본은 `bottom`이지만 설정을 바꾸지 않은 화면을 지키려고 기본은 `top`입니다). `bottom`이면 칸 격자가 탭 줄 높이만큼 위로 줄고, 그리기·누르기·끌기·가운데 클릭·오른쪽 단추 메뉴·진행 막대·안 읽음 점이 모두 같은 자리를 씁니다. **`left`·`right`는 세로 탭 줄입니다(kitty 0.48).** 탭마다 한 줄씩 위에서 아래로 쌓고, 칸 격자는 탭 줄 폭만큼 가로로 줄어듭니다. 폭은 kitty처럼 기본 28칸(제목 방 24칸)이고 창 폭의 3분의 1을 넘지 않으며(창이 18칸보다 좁으면 자리 전부까지), `tab-title-max-length`를 정하면 그 길이의 제목이 잘리지 않을 만큼(제목 + 양옆 4칸 + `tab-bar-style`이 쓰는 칸)입니다. 제목은 탭 왼쪽에서 시작해 방보다 길면 `…`으로 잘리고, 다 들어가면 탭 사이에 빈 줄(탭 높이의 절반)을 두며 모자라면 빈 줄을 없앱니다. 그래도 모자라면 앞의 탭만 그리고 마지막 줄에 `…`을 그립니다(그린 탭만 누를 수 있고 나머지는 키·팔레트로 고릅니다). 탭 아래 빈 줄을 눌러도 그 탭입니다. `macos-titlebar-style`과는 따로입니다: 제목 막대 밑 비움은 늘 위쪽이고 세로 줄은 그 밑에서 창 끝까지입니다 |
| `tab-bar-margin-width` | 0 이상의 수(pt) | `0` | 탭 줄 좌우 여백(kitty `tab_bar_margin_width`). 탭이 이만큼 안쪽에서 시작하고 끝나며 여백에는 탭 줄 바탕만 보입니다. 누르기도 같은 범위입니다. 세로 탭 줄에서는 탭 묶음 위·아래 여백입니다 |
| `tab-bar-margin-height` | 두 수(pt), 예 `4 2` | `0 0` | 첫째는 창 가장자리와 탭 줄 사이, 둘째는 탭 줄과 칸 사이(kitty `tab_bar_margin_height`). 여백에는 창 바탕이 보이고 누르기는 받지 않습니다. 수가 둘이 아니면 경고하고 이전 값을 둡니다. 음수는 0입니다 |
| `active-tab-foreground` `active-tab-background` | 색 · `none` | 정하지 않음 | 고른 탭의 글자·바탕색. 정하지 않으면 지금처럼 테마의 글자색·바탕색(모든 모양에 쓰임) |
| `inactive-tab-foreground` `inactive-tab-background` | 색 · `none` | 정하지 않음 | 고르지 않은 탭의 글자·바탕색. 정하지 않으면 글자는 흐린 글자색, 바탕은 `default`에서는 막대 바탕이 보이고 다른 모양에서는 테마에서 고른 한 단계 밝은 색입니다 |
| `active-tab-font-style` `inactive-tab-font-style` | `normal` `bold` `italic` `bold-italic` | `normal` | 탭 제목 글꼴 모양. 비례 제목 글꼴(`window-title-font-family`)에서는 글자 사이 간격을 보통 모양으로 재므로 굵은 글꼴 폭이 다르면 조금 다릅니다 |
| `tab-bar-background` | 색 · `none` | 정하지 않음 | 탭 줄 바탕색. 정하지 않으면 지금의 막대 색 |
| `tab-title-template` | 글 | `"{bell_symbol}{activity_symbol}{title}"` | 탭 제목 틀(kitty `tab_title_template`의 안전한 일부). 받는 이름: `{title}` `{index}`(1부터) `{num_windows}` `{num_window_groups}` `{bell_symbol}` `{activity_symbol}` `{max_title_length}` `{tab.active_wd}`(OSC 7) `{tab.active_exe}`(전경 프로세스 이름) `{tab.last_focused_progress_percent}` `{tab.progress_percent}`(OSC 9;4) `{sup.index}` `{sub.index}`(위·아래 첨자), 꾸밈 `{fmt.fg.red}` `{fmt.fg.tab}` `{fmt.fg.default}` `{fmt.fg.color9}` `{fmt.fg._ff8800}` `{fmt.bg.…}` `{fmt.bold}` `{fmt.nobold}` `{fmt.italic}` `{fmt.noitalic}` `{fmt.reset}`, `{{`·`}}`는 중괄호 글자. 값이 없는 `{layout_name}` `{session_name}` `{keyboard_mode}` `{custom}` 등은 빈 글자입니다. 파이썬 표현식(`{layout_name[:2].upper()}`)·`!r`·`:형식`·모르는 이름은 경고하고 이전 틀을 둡니다(설정이 코드를 실행하지 않습니다). 프로그램이 보낸 제목 안의 `{…}`는 다시 해석하지 않고 글자 그대로 보입니다. `{bell_symbol}`·`{activity_symbol}`이 틀에 없고 값이 있으면 kitty처럼 빨강으로 앞에 붙입니다. 따옴표 없이 비운 값은 기본 틀입니다. kitty 기본 틀과 달리 진행률 글자와 빨강 꾸밈이 없습니다(진행은 탭 아래 막대) |
| `active-tab-title-template` | 글 · `none` | `none` | 고른 탭만 쓰는 틀. `none`이면 `tab-title-template` |
| `bell-on-tab` | 글 · `yes` `no` | `"🔔 "` | 보지 않는 탭에서 벨이 울렸을 때 제목에 붙일 글(kitty `bell_on_tab`). `yes`·`y`·`true`는 기본 기호, `no`·`n`·`false`·`none`은 빈 글자. 앞뒤 공백은 따옴표로 감쌉니다. 벨 표시 자체는 `bell-features`의 `title`이 켭니다 |
| `tab-activity-symbol` | 글 · `none` | `none` | 보고 있지 않은 칸에 새 출력이 오면 제목에 붙일 글(kitty `tab_activity_symbol`). 탭을 보면 지웁니다 |
| `tab-title-max-length` | 정수 | `0` | 제목이 쓸 수 있는 칸 수(kitty `tab_title_max_length`). 넘으면 `max-1`칸 + `…`. 0이면 제한 없음(탭 폭에 맞춰 줄이는 것은 그대로). 세로 탭 줄에서는 줄 폭도 이 길이에 맞춥니다(0이면 28칸) |
| `window-title-bar` | `top` `bottom` | `top` | 칸마다 제목 막대를 칸 글자 영역의 위나 아래에 둡니다(kitty `window_title_bar`). 막대는 글자 한 줄 높이이고 보이면 그 칸의 글자 영역이 한 줄 줄어듭니다(칸 줄 수가 하나 준다, 프로그램은 줄어든 크기를 받습니다) |
| `window-title-bar-min-windows` | 정수 | `0` | 탭에 보이는 칸이 이 수 이상일 때만 막대를 보입니다(kitty `window_title_bar_min_windows`). `0`은 안 보임(기본, 설정이 없으면 칸 배치와 픽셀이 지금과 같습니다), `1`은 칸이 하나여도 늘 보임, `2`는 칸이 둘 이상일 때. 크게 보기 중에는 보이는 칸이 하나로 셉니다. 칸이 한 줄뿐이면 두지 않습니다 |
| `window-title-template` | 글 | `"{fmt.fg.red}{bell_symbol}{activity_symbol}{fmt.fg.window}{progress_percent}{title}"` | 칸 제목 막대 틀(kitty `window_title_template`의 안전한 일부, 탭 제목 틀과 같은 해석기). 받는 이름: `{title}` `{is_active}` `{bell_symbol}` `{activity_symbol}` `{progress_percent}`(진행 표시가 있을 때 `[42%] `·`[…] `) `{window}`·`{window.id}` `{window.wd}`(OSC 7 작업 폴더) `{window.columns}` `{window.lines}`, 꾸밈 `{fmt.fg.색}`·`{fmt.bg.색}`(`window`는 막대의 글자·바탕색)·`{fmt.bold}`·`{fmt.italic}`·`{fmt.reset}`. 파이썬 표현식·`{custom}`·`{index}` 같은 탭 틀의 이름은 받지 않고 경고합니다. 칸 안 프로그램이 보낸 제목·작업 폴더는 값으로만 끼우고 다시 해석하지 않습니다 |
| `active-window-title-template` | 글 · `none` | `none` | 고른 칸만 쓰는 틀. `none`이면 `window-title-template` |
| `window-title-bar-active-foreground` `window-title-bar-active-background` | 색 · `none` | 정하지 않음 | 고른 칸 막대의 글자·바탕색. 정하지 않으면(`none`) kitty처럼 탭 줄의 고른 탭 색(`active-tab-foreground`·`active-tab-background`, 이것도 없으면 테마의 글자색·바탕색) |
| `window-title-bar-inactive-foreground` `window-title-bar-inactive-background` | 색 · `none` | 정하지 않음 | 고르지 않은 칸 막대의 글자·바탕색. 정하지 않으면 탭 줄의 안 고른 탭 색 |
| `window-title-bar-align` | `left` `center` `right` | `center` | 막대 안 글의 맞춤. 가운데는 막대 칸 수에서 글 칸 수를 뺀 것의 절반 칸을 앞에 둡니다(kitty와 같음) |
| (탭 줄 마우스) | 설정 키 없음 | 항상 | 탭 줄이 보일 때 탭 줄 위에서만 쓰입니다(Ghostty 1.4). **왼쪽 누르기**는 그 탭을 고르고, **가운데 클릭**은 그 탭을 닫습니다. 키로 탭을 닫을 때(`close_tab`)와 같은 길이라 실행 중인 프로그램이 있으면 `confirm-close-surface`에 따라 확인 막대를 띄우고, 닫은 탭은 `undo-timeout` 안에 되살릴 수 있습니다. 칸 안 가운데 클릭 설정(`middle-click-action`)과는 상관없습니다. **두 번 누르기**(시스템 두 번 누르기 간격, `click-repeat-interval`이 0이 아니면 그 값)는 그 탭의 제목 입력 막대(`prompt_tab_title`과 같음)를 엽니다. Ghostty는 탭 줄 안에서 바로 고치지만 Kkaebi는 인라인 편집이 없어 이미 있는 입력 막대를 씁니다. **끌기**는 탭을 누른 채 6px 넘게 움직였다 놓으면 놓은 자리의 탭 위치로 옮깁니다(`move_tab`과 같은 순서 바꾸기이고 고른 탭이 따라갑니다). 탭 줄 밖에서 놓으면 처음·끝 위치입니다. 탭이 하나면 아무것도 하지 않고, 끄는 동안 다른 누름은 아무 데도 가지 않으며 마우스 보고도 하지 않습니다. 끄는 자리를 미리 보이는 표시와 다른 창으로 끌기는 없습니다. **오른쪽 클릭**(macOS)은 그 탭을 고르고 메뉴를 띄웁니다: "탭 제목 바꾸기…"와 탭 색 열 가지(없음·파랑·보라·분홍·빨강·주황·노랑·초록·청록·그래파이트, Ghostty 1.4.0 `TerminalTabColor`와 같은 목록·순서). 색은 동그란 견본 그림이 붙고, 지금 색은 견본에 강조 고리가 둘리고 이름 뒤에 ✓가 붙습니다. 고른 색은 그 탭 제목 오른쪽 끝에 작은 점으로 보이고(고른 탭과 아닌 탭이 같음, 없음이면 점 없음) 탭을 옮기거나 닫았다 되살려도, `window-save-state`로 되살려도 따라옵니다. 색은 Apple의 macOS 시스템 색(청록은 `systemMint`, 그래파이트는 `systemGray`)의 sRGB 값이고 바탕이 어두운지에 따라 밝은 쪽·어두운 쪽 값을 고릅니다(값은 이 기계에서 재지 않았습니다). Ghostty에는 이 색을 정하는 키 동작·설정 키가 없어 Kkaebi에도 없습니다(메뉴로만 고릅니다). 다른 점: Ghostty는 오른쪽 클릭한 탭을 고르지 않고 그 탭에 메뉴를 띄우지만 Kkaebi는 그 탭을 먼저 고릅니다. 실제 창에서 눈으로 확인하지 않았고 순수 함수 시험(`tabbar.rs`·`tabcolor.rs`·`state.rs`)으로만 확인했습니다. **탭 묶음(#933)**: 묶음의 첫 탭 앞에 묶음 색 알약 머리표가 서고(이름 양옆 한 칸, 이름은 20칸까지, 접히면 `+가려진 수`) 묶음의 탭에는 묶음 색 줄이 붙습니다(가로 줄은 탭 아래, 세로 줄은 칸에서 먼 쪽 가장자리, 색이 없는 묶음은 회색). 머리표를 **왼쪽으로 누르면** 접고 펴고, **오른쪽으로 누르면** 접기·펴기, 이름 바꾸기, 묶음 색(하위 메뉴), 묶음 풀기 메뉴가 뜹니다(macOS). 탭 메뉴에는 색 아래에 새 묶음으로 묶기·옆 탭의 묶음에 넣기(할 수 있을 때만)·묶음에서 빼기·이름·접기·묶음 색이 붙습니다. **끌기**는 놓은 자리의 탭이 든 묶음을 이어받습니다(묶음의 탭 위에 놓으면 그 묶음에 들어가고, 묶음 없는 탭 위에 놓으면 나옵니다). 묶음 머리표 위에 놓으면 그 묶음 맨 앞에 들어갑니다. 빈 곳(맨 끝 아래)에 놓으면 끝 항목에 놓은 것으로 봅니다(끝이 머리표면 그 묶음에 들어갑니다). 묶음째 끌어 옮기기는 없습니다. 접힌 묶음의 탭은 탭 줄에서 빠지므로(고른 탭만 남음) 그 탭 위로는 놓을 수 없습니다. 새 창으로 떼어 낸 탭은 묶음에서 빠집니다(묶음은 창마다 따로입니다). 새 탭은 묶음 한가운데에 끼지 않고 묶음 바로 뒤에 열리며, 닫은 탭을 `undo`로 되살리면 닫을 때의 묶음으로 돌아옵니다(그 묶음이 남아 있을 때) |
| `mouse-hide-while-typing` | `true` / `false` | `false` | |
| `command` | 명령 | 로그인 셸 | `/bin/sh -c "exec <명령>"`으로 띄웁니다. 모든 새 칸에 쓰고, 첫 칸은 아래 `initial-command`가 이깁니다 |
| `initial-command` | 명령 | 없음 | 앱을 켤 때 처음 만드는 칸에만 쓰는 명령(Ghostty와 같음, 형식은 `command`와 같음). 이후 칸은 `command`를 씁니다. 명령줄 `-e`가 있으면 `-e`가 이기고, 창 상태 복원(`window-save-state`)은 하지 않습니다. `startup-session`이 있으면 세션 파일이 이기고 이 키는 쓰지 않습니다 |
| `wait-after-command` | `true` / `false` | `false` | 명령이 끝나도 칸을 닫지 않고 안내를 그린 채 남깁니다. 수정 키가 아닌 키를 아무거나 누르면 닫습니다(입력기가 확정한 글도 키로 칩니다. 한국어 입력 소스에서 조합 중인 글자로는 닫지 않아, 글자 키 하나는 조합만 시작하고 다음 키에서 닫힙니다). 스크립트·디버깅용입니다 |
| `abnormal-command-exit-runtime` | 밀리초 정수 | `250` | 칸을 띄운 지 이 시간보다 짧게 끝나면 비정상으로 보고, `wait-after-command`가 꺼져 있어도 칸을 남겨 안내를 그립니다(명령을 못 찾았을 때 칸이 깜빡 사라지지 않게). Ghostty처럼 macOS는 어떤 종료 코드든, Linux는 0이 아닐 때만 봅니다. `0`이면 끕니다. `btctl new --command`로 띄운 칸에도 같습니다 |
| `startup-session` | 경로 / `none` | 없음 | kitty `startup_session`처럼 시작할 때 읽는 세션 파일(탭·칸·작업 폴더·실행할 명령을 손으로 쓴 시작 배치). 문법과 우리 칸 나누기와의 대응은 아래 "kitty 세션 파일" 절. `~`와 `$변수`를 풀고 **상대 경로는 설정 폴더(`~/.config/kkaebi`) 기준**입니다. 빈 값·`none`은 쓰지 않음. 명령줄 `--session`이 이기고, 명령줄 `-e`·`--cwd`로 띄울 때는 이 설정을 쓰지 않습니다(kitty와 같음). 정하면 이 실행에서는 창 상태 복원(`window-save-state`)과 `initial-command`를 하지 않습니다. 설정을 다시 읽어도 이미 뜬 창은 바뀌지 않습니다(시작할 때만 읽음) |
| `initial-window` | `true` / `false` | `true` | `false`면 켤 때 창을 만들지 않습니다. 앱은 메뉴 막대에 남고(Dock 아이콘을 눌러도 창이 열리지는 않습니다) 메뉴(새 창)·`btctl new`·전역 단축키(퀵 터미널)로 창을 엽니다. 명령줄 `-e`로 켠 경우는 창을 만듭니다. `window-save-state`로 되살리는 것도 하지 않습니다 |
| `quit-after-last-window-closed` | `true` / `false` | macOS `false`, Linux `true` | 마지막 창을 닫으면 앱을 끝냅니다. macOS 기본이 `false`라 마지막 창을 닫아도 앱이 남고(메뉴로 새 창), ⌘Q로 끝냅니다. 명령줄 `-e`로 켜면 이 값을 `true`로 두고 `quit-after-last-window-closed-delay`는 지웁니다 |
| `quit-after-last-window-closed-delay` | 기간(`30s`, `1m` 등) | 없음 | 위가 `true`일 때 마지막 창을 닫고 이만큼 기다렸다가 끝냅니다. 그 사이 창을 열면 취소합니다. 1초보다 짧으면 1초로 올립니다. 없으면 바로 끝냅니다. `initial-window = false`로 켠 뒤 창이 하나도 안 열려도 이 시간이 지나면 끝냅니다 |
| `working-directory` | `home` `inherit` 경로 | `inherit` | 첫 창의 폴더. 새 창·탭·분할은 위의 `*-inherit-working-directory`가 켜져 있으면 지금 칸의 폴더를 이어받음 |
| `title` | 글 | 셸이 보낸 제목 | 창 제목을 고정 |
| `keybind` | `트리거=동작` | 아래 표 | 아래 "키 묶음" |
| `command-palette-entry` | `title:…,action:…,description:…` | 기본 항목 | 명령 팔레트(Ghostty 1.2)에 항목을 더합니다. 여러 줄이 쌓이고, `command-palette-entry = clear`는 기본 항목과 그 앞에 쓴 항목을 모두 지우고, 빈 값(`command-palette-entry =`)은 그 앞에 쓴 항목을 지우고 기본 항목으로 되돌립니다(Ghostty 1.4). 아래 "팔레트 항목" |
| `config-file` | 경로(`?` 붙이면 선택) | | 그 자리에서 읽어 넣음. 8단계까지 |
| `import-ghostty` | `true` / `false` | `false` | Kkaebi 키. Ghostty 설정을 옮겨 올 때 |
| `clipboard-write` | `allow` / `deny` / `ask` | `allow` | 프로그램이 OSC 52로 클립보드에 쓰기(AI CLI의 `/copy`). iTerm2의 `OSC 1337 ; Copy=:base64`(`it2copy`)도 OSC 52 쓰기와 같은 길이라 이 설정과 크기 상한을 똑같이 따릅니다(Ghostty처럼 `=` 바로 뒤 `:`만 받고 `?`는 읽기가 아니라 버립니다). kitty 클립보드 프로토콜(OSC 5522)의 쓰기도 같은 정책입니다(`deny`는 `EPERM`, 글 종류(`text/plain`)만 쓰고 다른 종류만 있으면 `ENOSYS`). 보고 있는 창의 고른 칸(화면을 나눴으면 키 입력을 받는 칸)에서 온 것만 받습니다. `ask`는 쓸 글 앞부분을 창 안 막대로 보이고 묻습니다(`y` 허용, `n`·Esc 거절, Enter는 허용 아님). 터미널이 DA1(`CSI c`)에 답하는 `?62;22;52c`의 52(클립보드 접근)는 `deny`일 때만 빠집니다 |
| `clipboard-read` | `allow` / `deny` / `ask` | `ask` | 프로그램이 OSC 52로 클립보드 읽기. kitty 클립보드 프로토콜(OSC 5522)의 읽기와 붙여넣기 이벤트(모드 5522)의 일회용 암호 읽기도 같은 정책입니다(`deny`는 `EPERM`입니다. 종류 목록만 묻는 요청과 비어 있는 클립보드는 `ask`에서도 묻지 않습니다. 보고 있지 않은 칸·읽기 전용 칸·다른 확인이 떠 있을 때의 요청은 묻지 않고 거절합니다). `ask`는 읽어 갈 글 앞부분을 창 안 막대로 보이고 묻습니다(`y` 허용, `n`·Esc 거절, Enter는 허용 아님). Ghostty처럼 기본은 `ask`입니다. 읽기를 아예 막으려면 `clipboard-read = deny` |
| `shell-integration` | `detect` `none` `zsh` `bash` `fish` `nushell` `elvish` | `detect` | 탭의 셸에 셸 통합을 싣습니다(아래 "셸 통합") |
| `shell-integration-features` | `cursor` `sudo` `title` `ssh-env` `ssh-terminfo` `path`(쉼표로, 앞에 `no-`면 끔), `true` `false` | `cursor,title,path` | Ghostty 키. 셸 통합의 기능별 켜고 끄기. 적지 않은 기능은 기본값을 따르고, `true`·`false`는 모두 켜고 끕니다. 아래 "셸 통합 기능" |
| `notify-command-seconds` | 초 | `10` | Kkaebi 키(옛 키). 셸 통합으로 안 명령이 이만큼 넘게 걸려 끝나면 창을 보지 않을 때 데스크톱 알림. `0`이면 끔. `notify-on-command-finish`를 적으면 무시합니다 |
| `notify-on-command-finish` | `never` `unfocused` `always` | 적지 않음 | Ghostty 키. 명령이 끝났을 때 알릴 때. `unfocused`는 그 칸을 보고 있지 않을 때만. 적으면 아래 두 키를 따르고 `notify-command-seconds`는 무시합니다. 적지 않으면 옛 `notify-command-seconds` 동작(10초 넘게, 창을 보지 않을 때 데스크톱 알림만)입니다. Ghostty 기본은 `never`인데 Kkaebi는 이미 있던 동작을 지키려고 이렇게 둡니다. 셸 통합(OSC 133)이 있어야 합니다 |
| `notify-on-command-finish-action` | `bell` `notify`(쉼표로, 앞에 `no-`면 끔), `true` `false` | `bell` | Ghostty 키. `bell`은 벨이 울린 것처럼(`bell-features`를 따름), `notify`는 데스크톱 알림 |
| `notify-on-command-finish-after` | 기간(`5s`, `1m30s`) | `5s` | Ghostty 키. 명령이 이만큼 이상 걸려야 알립니다 |
| `desktop-notifications` | `true` `false` | `true` | Ghostty 키. 프로그램의 OSC 9·777 데스크톱 알림을 받을지. `false`면 버립니다(명령 끝 알림과 `btctl notify`는 그대로) |
| `progress-style` | `true` `false` | `true` | Ghostty 키. 프로그램의 OSC 9;4 진행 표시를 그릴지. `false`면 조용히 버립니다(탭 줄·칸 위 막대 모두 안 나옵니다) |
| (설정 키 없음) OSC 21337 | iTerm2 세션 상태 | 항상 받음 | iTerm2 Session Status(`OSC 21337 ; status=글 ; indicator=색 ; status-color=색 ; detail=글`, 끝맺음 BEL·ST)를 프로그램 상태(OSC 7501)의 뿌리 기록(id 없음)으로 바꿔 같은 탭 막대·데스크톱 알림 길로 보냅니다. 두 신호가 함께 오면 나중에 온 것이 그 기록을 바꿉니다. `status`가 있어야 하고(없으면 버림), 뜻은 `waiting`→`blocked`, `working`→`working`, `idle`→`idle`(대소문자 무시), 빈 값(지우기)→`idle`(탭 표시가 사라지고 알림 없음), 그 밖의 글→`working`이고 글은 알림 제목입니다. `detail`은 알림 본문(`msg`)입니다. `indicator`·`status-color`·모르는 키는 받아서 버리고(점·글자 색은 그리지 않음), 질의(`?`)는 없어 답하지 않습니다. `status`는 192자, `detail`은 2048자를 넘거나 제어 문자·잘못된 UTF-8이 있으면 보고 전체를 버리고, 한 줄은 4096바이트를 넘지 못합니다. 알림에 쓸 때는 7501과 같이 방향 글자 등을 지우고 자릅니다. `progress-style = false`는 `working` 막대만 숨깁니다 |
| `macos-dock-progress` | `true` `false` | `true` | Kkaebi 키(kitty 동작, macOS). 프로그램의 OSC 9;4 진행을 Dock 아이콘 아래쪽 막대로도 그립니다. 여러 칸이 진행 중이면 퍼센트가 있는 칸(보통·멈춤)의 평균을 하나로 그리고, 그런 칸이 없고 끝 모름만 있으면 끝 모름 막대(0에서 100을 오가는 채움)를 그립니다. 오류만 있으면 그리지 않습니다(kitty처럼). `progress-style = false`면 받지 않으므로 이 키와 상관없이 안 나옵니다. 끄면 Dock 아이콘은 그대로입니다 |
| `scrollbar` | `system` `never` `always` `scrolled` `hovered` `scrolled-and-hovered` `scrolled-or-hovered` | `system` | Ghostty 키(`system`·`never`)에 kitty의 값 다섯(`always`·`scrolled`·`hovered`·`scrolled-and-hovered`·`scrolled-or-hovered`)을 더했습니다. 언제 보이는지만 정하고 모양은 아래 `scrollbar-*` 키가 정합니다. `system`은 시스템 설정을 따릅니다(macOS). "스크롤 막대 보기"가 "항상"이면 스크롤백이 있는 동안 늘 오른쪽에 얇은 반투명 막대를 그리고, "스크롤할 때"나 "마우스나 트랙패드에 따라 자동으로"면 스크롤하는 동안과 그 뒤 1.2초 동안, 또는 마우스가 칸 오른쪽 끝 띠 위에 있을 때만 그립니다(스크롤백이 있을 때만). `never`는 그리지 않습니다. kitty 값은 시스템 설정을 읽지 않고 스크롤백이 있을 때만 따로 정합니다: `always`는 늘, `scrolled`는 맨 아래에서 위로 올라가 있는 동안(방금 스크롤했다는 1.2초가 아니라 올라가 있는 동안 내내), `hovered`는 마우스가 오른쪽 끝 띠 위에 있는 동안, `scrolled-and-hovered`는 둘 다일 때, `scrolled-or-hovered`는 어느 쪽이든. 겹치는 kitty 값은 `system`(시스템 설정의 "자동"과 비슷)과 `never`뿐이라 나머지를 같은 키에 받았습니다. 오른쪽 끝 띠에서 손잡이를 끌면 끄는 만큼 스크롤하고, 손잡이 밖 빈 곳을 누르면 시스템 설정 "스크롤 막대 클릭 시"가 "다음 페이지"일 때는 그쪽으로 한 쪽(보이는 줄 수에서 한 줄을 뺀 만큼)씩 옮기고, "누른 자리로 이동"일 때는 누른 곳이 손잡이 가운데가 되게 뛰며 이어서 끌 수 있습니다(누르고 있는 동안은 마우스를 프로그램에 보고하지 않고 글도 고르지 않으며, 막대가 있을 때만: 스크롤백이 없거나 대체 화면이면 평소 마우스). 분할 칸이면 칸마다 오른쪽 끝에 막대가 있고, 마우스로 분할 경계를 끄는 기능은 없어서 겹치는 일이 없습니다. 두 설정은 앱이 앞으로 올 때 다시 읽습니다(설정을 바꾸고 앱으로 돌아오면 반영됩니다). 읽지 못하거나 macOS가 아니면 "스크롤할 때"와 "다음 페이지"로 봅니다. 시스템 설정은 읽기만 합니다 |
| `scrollbar-width` | 0 이상의 수·`default` | `default` | kitty 키. 막대 폭, 칸 너비의 배수(kitty 기본 0.5). **`default`(안 적음)는 kitty 기본값이 아니라 지금까지 그리던 막대**입니다: 폭 6px×화면 배율. 소수점 아래는 kitty처럼 버립니다(칸 너비 9px에 0.5면 4px). 0이면 막대가 보이지 않습니다. 이 아래 `scrollbar-*` 모양 키는 모두 같은 규칙(안 적으면 지금 막대, 적으면 kitty 단위)입니다. 마우스를 받는 오른쪽 끝 띠는 지금 폭(12px×배율) 밑으로 줄지 않고, 간격과 넓은 폭이 더 넓으면 그만큼 넓어집니다 |
| `scrollbar-hover-width` | 0 이상의 수·`default` | `default` | kitty 키. 마우스가 오른쪽 끝 띠 위에 있을 때 막대 폭, 칸 너비의 배수(kitty 기본 1). 안 적으면 `scrollbar-width`와 같아 폭이 바뀌지 않습니다(지금 막대) |
| `scrollbar-radius` | 0 이상의 수·`default` | `default` | kitty 키. 손잡이 모서리의 둥글기, 칸 너비의 배수(kitty 기본 0.3). 안 적으면 직각입니다. 폭·길이의 절반을 넘으면 절반으로 줄이고 가장자리는 kitty처럼 1픽셀 부드럽게 그립니다 |
| `scrollbar-gap` | 0 이상의 수·`default` | `default` | kitty 키. 칸 오른쪽 가장자리와 막대 사이, 칸 너비의 배수(kitty 기본 0.1). 안 적으면 1px×배율입니다. kitty는 위·아래에도 같은 간격을 두지만 여기서는 오른쪽 가장자리만 바뀝니다(트랙이 격자 세로 범위와 같아야 누르기·끌기가 어긋나지 않습니다) |
| `scrollbar-min-handle-height` | 0 이상의 수·`default` | `default` | kitty 키. 손잡이 최소 길이, 칸 높이의 배수(kitty 기본 1). 스크롤백이 아주 길어도 이보다 짧아지지 않습니다. 안 적으면 20px입니다. 누르기·끌기도 같은 길이로 셉니다 |
| `scrollbar-handle-color` | `foreground` `selection-background` 색 | `foreground` | kitty 키. 손잡이 색. `foreground`는 지금 글자색, `selection-background`는 지금 고른 글 바탕색, 색은 `#rrggbb`·색 이름. 기본이 지금 막대의 색입니다 |
| `scrollbar-handle-opacity` | 0~1·`default` | `default` | kitty 키(kitty 기본 0.5). 안 적으면 지금처럼 평소 0.43(110/255), 마우스를 올리면 0.67(170/255)입니다. 적으면 마우스를 올려도 같은 값입니다(kitty처럼). 1을 넘는 값은 1로 봅니다 |
| `scrollbar-track-color` | `foreground` `selection-background` 색 | `foreground` | kitty 키. 트랙(손잡이가 움직이는 줄) 색. 규칙은 `scrollbar-handle-color`와 같습니다 |
| `scrollbar-track-opacity` | 0~1 | `0` | kitty 키. 트랙 투명도. 0이면 트랙을 그리지 않습니다(지금 막대, kitty 기본도 0) |
| `scrollbar-track-hover-opacity` | 0~1·`default` | `default` | kitty 키(kitty 기본 0.1). 마우스가 오른쪽 끝 띠 위에 있을 때 트랙 투명도. 안 적으면 `scrollbar-track-opacity`와 같아 트랙이 안 생깁니다 |
| `split-preserve-zoom` | `navigation`, `no-navigation` | `no-navigation` | Ghostty 키(1.3). `navigation`이면 칸을 크게 보는 중에 `goto_split`으로 옮겨도 크게 보기를 풀지 않고 새 칸을 크게 봅니다. 마우스로 칸을 누르거나 새로 나누기·닫기는 여전히 풉니다 |
| `app-notifications` | `clipboard-copy` `config-reload`(쉼표로, 앞에 `no-`면 끔), `true` `false` | `true` | Ghostty 키. 앱 자신의 알림 띠: 클립보드에 복사했을 때(OSC 52 쓰기·경로·링크 주소 복사), 설정을 다시 읽었을 때. 설정 경고가 있으면 `config-reload`를 꺼도 알립니다. Ghostty 문서는 GTK 전용이라고 하지만 Kkaebi는 같은 띠를 macOS에서 씁니다 |
| `bell-features` | `system` `attention` `title` `audio` `border`(쉼표로, 앞에 `no-`면 끔), `true` `false` | `attention,title` | 프로그램이 벨(BEL)을 울리면: `title`은 보지 않는 칸의 탭·창 제목 앞에 🔔를 붙이고 그 칸을 보면 뗍니다. `attention`은 창이 앞에 없을 때 Dock 아이콘을 튀기고, 앱이 앞에 없는 동안 벨이 울린 칸 수를 Dock 아이콘 배지로 답니다(99를 넘으면 `99+`, Ghostty 1.4.0 `setDockBadge`처럼. 앱이 앞에 오면 지웁니다). `system`은 시스템 경고음입니다(0.1초에 한 번까지). `audio`는 `bell-audio-path`의 소리 파일을 재생합니다(macOS만, 보고 있어도 납니다. 앞 소리가 아직 나는 중이거나 0.1초 안이면 건너뜁니다). `border`는 벨이 울린 칸 둘레(칸 바깥 사각형 안쪽)에 두께 3pt, 노랑(255, 204, 0) 알파 0.5 테두리를 두릅니다(기본은 꺼짐). 🔔와 달리 보고 있는 칸에서도 켜지고, 그 칸이 키를 받는 칸이 될 때(창이 포커스를 얻을 때 고른 칸, 칸 고르기·탭 바꾸기)와 그 칸에 키·IME 확정 글이 갈 때 뗍니다. 이미 고른 칸에 벨이 와도 켜지고 다음 키에서 꺼집니다. Ghostty가 켜고 끌 때 쓰는 0.3초 전환은 없이 바로 켜고 끕니다. `true`·`false`는 `border`도 켜고 끕니다. 실제 창에서 그린 모양은 아직 보지 않았습니다 |
| `bell-audio-path` | 파일 경로 | 없음 | `bell-features`에 `audio`가 있을 때 재생할 소리 파일(macOS가 읽을 수 있는 wav·aiff·mp3 등). `~/`는 홈, 상대 경로는 설정 파일이 있는 폴더 기준입니다. 파일을 읽지 못하면 소리 없이 지나갑니다. 빈 값은 지움 |
| `bell-audio-volume` | 0.0~1.0 | `0.5` | `audio`로 재생할 크기(시스템 볼륨 대비). 범위 밖은 0.0~1.0으로 자릅니다 |
| `visual-bell-duration` | 초와 곡선(예: `0.3`, `0.3 linear`, `0.5 ease-in ease-out`, `1 cubic-bezier(0.1, 0.7, 1, 0.1)`) | `0`(끔) | kitty `visual_bell_duration` 키. 벨이 울리면 그 칸 전체(칸 바깥 사각형, 글자 위)를 번쩍입니다. 실제 번쩍임은 적은 시간의 절반입니다(kitty 소스와 같음, kitty 문서는 "적은 시간 동안"이라 적음): 앞 절반은 세기가 0에서 1로 올라가고 뒤 절반은 1에서 0으로 내려갑니다. 곡선은 CSS easing 낱말(`linear` `ease` `ease-in` `ease-out` `ease-in-out` `step-start` `step-end`)과 `cubic-bezier()`·`steps()`·`linear()`를 받고(kitty와 같은 문법), 하나만 쓰면 올라갈 때와 내려갈 때 같이, 둘을 쓰면 차례로 올라갈 때·내려갈 때 씁니다. 곡선을 안 쓰면 `ease-in-out`입니다. 얹는 색은 `visual-bell-color` × 세기 × 0.4(밝은 색은 0.6)입니다. 벨이 쏟아지면 칸마다 하나의 번쩍임이 처음(세기 0)부터 다시 시작해 쌓이지 않고 밝아지지도 않습니다. 번쩍이는 동안만 16ms마다 다시 그리고 끝나면 깨우지 않습니다. `bell-features`(`border` 등)와는 **따로** 켜는 설정이라 함께 켤 수 있고, 서로 상대를 켜거나 끄지 않습니다. 창이 앞에 없거나 보고 있지 않은 칸에서도 번쩍입니다(kitty와 같다). macOS "동작 줄이기"는 보지 않습니다(kitty·Ghostty도 보지 않는다). 빛에 민감하면 끄세요. 틀린 값은 경고하고 앞 값을 둡니다. 실제 창에서 그린 모양은 아직 보지 않았습니다 |
| `visual-bell-color` | 색 또는 `none` | `none` | kitty `visual_bell_color` 키. `none`(또는 빈 값)이면 고른 글의 바탕색(`selection-background`, 정하지 않았으면 그 칸의 글자색)입니다. 너무 밝으면 어두운 색을 고르세요 |
| `clipboard-paste-protection` | `true` `false` | `true` | 괄호 붙여넣기를 쓰지 않는 프로그램에 줄바꿈(LF·CR)이 든 글을 붙여넣으면 먼저 묻습니다(줄바꿈이 바로 Enter가 되어 보지 못한 명령이 돌 수 있어서). ↩·`y` 붙여넣기, esc·`n` 버리기. 암호 입력 중인 칸이면 막대에 글 대신 줄 수만 보입니다 |
| `clipboard-paste-bracketed-safe` | `true` `false` | `true` | 괄호 붙여넣기 모드의 붙여넣기는 안전으로 봅니다. `false`면 그때도 줄바꿈이 있으면 묻습니다 |
| `paste-history-size` | 0 이상 100 이하의 정수 | `20` | 붙여넣기 기록(`paste_from_history`, 맥 기본 ⌘⇧H, 메뉴 "편집 > 붙여넣기 기록…", 명령 팔레트 "붙여넣기 기록")에 남기는 글의 수. `0`이면 끄고 지금까지의 기록도 지웁니다. 사람이 복사 명령(`copy_to_clipboard`)으로 복사한 글과 클립보드·선택 클립보드·가운데 단추·오른쪽 클릭으로 붙여넣은 글, 힌트(`hints`)의 붙여넣기 글만 앱 메모리에 남고 디스크에는 쓰지 않으니 앱이 끝나면 사라집니다. `copy-on-select`의 자동 복사, 프로그램이 OSC 52로 쓴 글, AppleScript·`btctl`이 넣은 글, 끌어다 놓은 파일 경로, 암호 입력 중·보안 입력이 켜진 때의 글은 남기지 않습니다. 글 하나는 1MiB까지(넘으면 남기지 않음), 기록 전체는 32MiB까지(넘으면 오래된 글부터 버림)입니다. 같은 글은 맨 앞으로 옮기고, 목록은 글을 한 줄로 줄여(제어 문자는 공백, 방향 글자는 지움) 보이지만 고른 글은 원래 글이 사람의 붙여넣기와 같은 길(읽기 전용 칸 거름, 줄바꿈 확인, 괄호 붙여넣기 틀, 위험 제어 바이트 바꾸기)로 들어갑니다. 설정을 다시 읽으면 바로 반영됩니다 |
| `paste-actions` | `quote-urls-at-prompt` `replace-newline` `confirm-if-large` `confirm` `replace-dangerous-control-codes` `no-op`(쉼표로 이음) | 없음(`no-op`) | 붙여넣기 때 할 일을 고릅니다(kitty `paste_actions`의 값 이름 그대로, kitty 0.51.1). 값은 얹지 않고 줄마다 통째로 바꿉니다. 이름 하나라도 모르면 kitty처럼 값 전체를 버리고 경고합니다. `quote-urls-at-prompt`: 커서가 셸 프롬프트에 있고(셸 통합의 OSC 133이 필요합니다. 없으면 하지 않습니다) 글이 `http://`·`https://`·`file://` 같은 `scheme://`로 시작하는 URL(scheme은 kitty `url_prefixes` 기본 15개: `file ftp ftps gemini git gopher http https irc ircs kitty mailto news sftp ssh`, `mailto:`·`irc:`는 `//` 없이도)이면 셸 낱말 하나가 되게 작은따옴표로 감쌉니다(Python `shlex.quote`와 같아서 `a.com/x`처럼 안전한 글자뿐이면 그대로이고, 안의 작은따옴표는 `'"'"'`로 바꿉니다). `replace-newline`: 줄바꿈(CRLF·LF·CR)을 공백 하나로 바꿔 묻지 않고 한 줄로 넣습니다(kitty는 LF를 `ESC E`로 바꾸지만 붙여넣는 글의 ESC는 공백이 되므로 공백입니다). 괄호 붙여넣기를 쓰는 편집기에서도 여러 줄이 한 줄이 되니 필요할 때만 켜세요. `confirm-if-large`: 글이 16KiB(UTF-8 16384바이트)를 넘으면 먼저 묻습니다(막대에는 크기만 보이고 글은 보이지 않습니다. `clipboard-paste-protection`과 따로 켜고 끕니다. AppleScript `input text`는 확인 막대에 답할 수 없어 오류를 받습니다). 위험한 제어 바이트 16종을 공백으로 바꾸는 것(`replace-dangerous-control-codes`)과 줄바꿈 확인(`clipboard-paste-protection`)은 이 값과 상관없이 늘 합니다. `confirm`·`replace-dangerous-control-codes`·`no-op`은 받기만 하고 하는 일이 없어 kitty 설정을 그대로 옮겨도 됩니다. `filter`는 외부 프로그램(`paste-actions.py`)을 돌리는 동작이라 넣지 않았습니다(경고하고 건너뜁니다). 기본이 꺼짐인 까닭은 kitty 기본(`quote-urls-at-prompt,confirm`) 중 앞의 것이 붙여넣는 글을 바꾸고, `confirm-if-large`는 kitty도 기본에서 끄기 때문입니다 |
| `confirm-close-surface` | `true` `false` `always` | `true` | 칸·탭·창을 닫거나 끝낼 때(⌘W, ⌥⌘W, 창 닫기 단추, ⌘Q) 프로그램이 도는 칸이 있으면 창 위쪽에 확인 막대를 띄웁니다. ↩·`y`면 닫고 esc·`n`이면 그만둡니다. 셸 통합이 있으면 명령이 도는 중인지로, 없으면 전경 프로세스가 셸 자신인지로 봅니다. `always`는 셸이 살아 있으면 늘 묻습니다. Dock 메뉴나 로그아웃으로 끝낼 때는 묻지 못합니다 |
| `resize-overlay` | `always` `never` `after-first` | `after-first` | 칸의 칸·줄 수가 바뀌면 칸 안에 `80 × 24`를 보입니다. `after-first`는 칸을 만든 직후(0.5초 안)의 크기 맞추기에는 보이지 않습니다 |
| `resize-overlay-position` | `center` `top-left` `top-center` `top-right` `bottom-left` `bottom-center` `bottom-right` | `center` | 크기 표시 자리 |
| `resize-overlay-duration` | 기간(`750ms`, `2s`, `1m30s`; 단위 `y` `d` `h` `m` `s` `ms` `us` `ns`) | `750ms` | 크기 표시가 보이는 시간 |
| `undo-timeout` | 기간(`5s`, `1m30s` 등 `resize-overlay-duration`과 같은 문법) | `5s` | 닫은 칸·탭을 되살릴 수 있는 시간(Ghostty와 같은 뜻). 칸·탭을 직접 닫으면(⌘W, ⌥⌘W) 셸을 바로 끝내지 않고 이 시간 동안 들고 있다가 `undo`(⌘Z, ⇧⌘T)로 원래 자리에 되살립니다. 시간이 지나면 그때 셸이 끊깁니다. 일마다 따로 셉니다. `0s`면 끕니다(바로 끊음). 셸이 스스로 끝나 닫힌 칸·창 닫기·앱 끝내기는 되살리지 않습니다. 들고 있는 동안 셸은 계속 돌며 출력을 받습니다 |
| `minimum-contrast` | `1`~`21` | `1` | 글자색과 바탕의 명암비(WCAG)가 이보다 낮으면 글자를 흰색이나 검은색(바탕과 명암비가 큰 쪽)으로 그립니다. `1`이면 끔. 3이면 대개 읽힙니다. 상자 그림·블록·레거시 컴퓨팅 기호·파워라인 글자에는 걸지 않습니다(Ghostty처럼). 밑줄·윗줄·취소선(밑줄 색을 정한 것도)에는 걸립니다 |
| `focus-follows-mouse` | `true` `false` | `false` | 화면을 나눴을 때 마우스가 올라간 칸을 고릅니다(끌어 고르는 중에는 바꾸지 않음) |
| `mouse-scroll-multiplier` | 수, `discrete:수`, `precision:수`(쉼표로 둘) | `discrete:3,precision:1` | 휠 배율. `discrete`는 줄 단위 기기(마우스 휠), `precision`은 픽셀 단위 기기(트랙패드). 접두 없는 수는 둘 다. 0.01~10000 |
| `pixel-scroll` | `true` `false` | `false` | 트랙패드(픽셀 값을 보내는 기기, macOS 관성 사건 포함)로 스크롤백을 줄보다 작은 단위로 올려 봅니다(kitty `pixel_scroll`, Ghostty 1.4.0에는 없음). 켜면 `mouse-scroll-multiplier`의 `precision` 배율을 곱한 픽셀을 줄로 모으지 않고 스크롤백에 그대로 더하고, 화면 맨 위 줄이 위로 잘리고 맨 아래에 다음 줄이 걸쳐 보입니다. 안쪽 프로그램이 스크롤을 다루는 때(마우스 보고 모드, 대체 화면)와 마우스 눈금 휠은 이 키와 상관없이 줄 단위입니다. kitty 그림이 보이는 화면은 줄에 맞춥니다. 맨 아래로 돌아오거나(키 입력) 줄 단위로 스크롤하면(`scroll_page_*`, 끌기 스크롤) 걸친 픽셀이 없어집니다. 마우스로 누르거나 고르거나 링크를 찾을 때는 밀린 만큼을 셈합니다. 끄면 이 키가 없던 때와 바이트·픽셀이 같습니다 |
| `selection-word-chars` | 글자들(`\t`·`\\` 풂) | `` \t'"│`\|:;,()[]{}<>$``(맨 앞 공백 포함) | 두 번 눌러 단어를 고를 때 끊는 글자. 공백을 넣으려면 큰따옴표로 감쌉니다. 글을 찍지 않은 칸은 늘 경계입니다. 경계 글자 위를 누르면 이어진 경계 글자 구간만 고릅니다([두 번·세 번 누르기](#두-번세-번-누르기-고르기)) |
| `quick-terminal-position` | `top` `bottom` `left` `right` `center` | `top` | 퀵 터미널이 붙는 가장자리. 메뉴 막대와 Dock을 뺀 영역에 놓습니다 |
| `quick-terminal-size` | `40%`, `300px`, 둘을 쉼표로(`50%,800px`) | `40%` | 첫 값은 주축(위·아래면 높이, 왼쪽·오른쪽·가운데면 폭), 둘째 값은 다른 축(없으면 위·아래·왼쪽·오른쪽은 끝까지, 가운데는 첫 값과 같게). 단위가 없으면 잘못된 값입니다. px는 화면의 점 단위입니다 |
| `quick-terminal-screen` | `main` `mouse` `macos-menu-bar` | `main` | 퀵 터미널이 뜨는 화면: 앞에 있는 창의 화면, 마우스가 있는 화면, 메뉴 막대가 있는 화면 |
| `quick-terminal-autohide` | `true` `false` | `true` | 포커스를 잃으면 숨습니다. `quick-terminal-space-behavior = move`에서 Space를 옮겨 포커스를 잃었으면 숨지 않고 새 Space에 다시 뜹니다(Ghostty와 같음, macOS) |
| `quick-terminal-animation-duration` | 초 | `0.2` | 들어오고 나가는 움직임의 길이. `0`이면 움직이지 않습니다. 가운데(`center`)는 움직이지 않습니다 |
| `quick-terminal-space-behavior` | `move` `remain` | `move` | Space(데스크톱)를 옮길 때 퀵 터미널이 따라오는가(`move`: 지금 Space로 따라옴, `remain`: 처음 연 Space에 남음). 퀵 창이 포커스를 받을 때 `NSWindow.collectionBehavior`를 정합니다(macOS). 실제 창에서는 아직 확인하지 않았습니다 |
| `panel-edge` | `top` `bottom` `left` `right` `center` `none` `center-sized` | `top` | `toggle_panel`이 여는 패널이 붙는 가장자리(kitty `panel --edge`). 메뉴 막대와 Dock을 뺀 영역에 놓습니다. `center`는 그 영역 전체, `none`은 왼쪽 위에 정한 크기로, `center-sized`는 가운데에 정한 크기로. `background`(바탕 화면 뒤 위젯)는 하지 않습니다. 아래 "화면 가장자리 패널" 절 |
| `panel-lines` · `panel-columns` | `2` `2c`(칸) `30px`(점) `0`(그 축은 끝까지) | `1` · `1` | 패널의 높이(줄)와 폭(칸)(kitty `--lines`·`--columns`). 위·아래 패널은 폭이, 왼쪽·오른쪽 패널은 높이가 끝까지라 이 값을 쓰지 않습니다. 칸 수는 1000, 점은 20000까지. 음수·소수·단위 오타는 경고하고 앞의 값을 둡니다 |
| `panel-margin-top` · `panel-margin-left` · `panel-margin-bottom` · `panel-margin-right` | 점(0~20000) | `0` | 패널의 바깥 여백(kitty `--margin-*`). kitty 문서처럼 붙은 쪽의 반대편에는 뜻이 없습니다(위 패널의 `panel-margin-bottom` 등). `center`는 네 여백으로 줄고 `none`은 왼쪽·위 여백만큼 옮기며 `center-sized`는 여백을 쓰지 않습니다 |
| `panel-layer` | `top` `bottom` `overlay` | `top` | 창 층(kitty `--layer`). `bottom`은 보통 창 바로 아래, `top`·`overlay`는 보통 창 위(winit이 메뉴 층 가까이까지는 못 올려 둘은 같습니다). kitty의 기본은 `bottom`이지만 macOS에서는 모든 앱 창에 가려져 터미널 패널로는 쓸 수 없어 `top`입니다. `background`는 하지 않습니다 |
| `panel-screen` | `main` `mouse` `macos-menu-bar` | `main` | 패널이 뜨는 화면(`quick-terminal-screen`과 같은 값). 보일 때마다 다시 고릅니다. kitty `--output-name`(화면 이름으로 고르기)은 하지 않습니다 |
| `panel-command` | 명령 | 없음(기본 셸) | `toggle_panel`이 패널에서 돌릴 명령. **셸을 거치지 않고** 따옴표와 `\`를 받는 빈칸 나누기로 갈라 프로그램과 인자 배열로 띄웁니다(`command`가 `/bin/sh -c`를 거치는 것과 다릅니다. 파이프·리디렉션은 `sh -c '…'`로 직접). 없으면 `command` 설정과 상관없이 기본 셸입니다. 따옴표가 닫히지 않으면 패널을 열지 않고 알립니다 |
| `window-save-state` | `default` `always` `never` | `default` | 앱을 끌 때(Cmd-Q) 창 크기·자리, 탭, 분할(비율), 칸의 작업 폴더, 사람이 붙인 탭·창·칸 제목(`set_tab_title`·`set_window_title`·`set_surface_title`과 `prompt_*`)과 탭 색(탭 오른쪽 단추 메뉴로 고른 것), 탭 묶음(#933: 묶음의 이름·색·접힘과 탭이 든 묶음. 묶음이 없던 옛 파일은 묶음 없음으로 읽고, 파일에서 읽은 이름은 다시 다듬으며, 떨어져 있는 같은 묶음의 탭은 첫 구간만 묶음으로 둡니다)을 적어 두고 다음에 켤 때 새 셸로 되살립니다. 프로그램이 OSC로 정한 제목과 돌던 프로그램은 되살리지 않습니다. 화면 내용은 기본으로 되살리지 않고, 아래 `window-save-state-scrollback`을 켜면 되살립니다. 제목·탭 색이 없던 옛 상태 파일도 읽고(모르는 색 이름은 그 탭만 색 없이 엽니다), 읽은 제목은 제어 문자를 지우고 200자로 자릅니다. 마지막 창을 닫아 꺼진 경우와 `-e`·`--cwd`로 띄운 경우는 되살리지 않습니다. 세션 파일(`startup-session`·`--session`)로 시작하면 그 실행에서는 되살리지 않고 세션 파일의 배치로 엽니다(끌 때의 저장은 그대로라 다음 켤 때는 이 실행의 창이 저장 대상입니다) |
| `window-save-state-scrollback` | `true` / `false` | `false` | Kkaebi 키(kitty `restore_session_after_logout`·Windows Terminal 버퍼 복원 참고). `window-save-state`가 켜져 있을 때만 뜻이 있습니다. 켜면 앱을 끌 때 칸마다 기본 화면(vim 등 대체 화면은 저장하지 않음)의 스크롤백과 보이는 줄의 글·색·굵게 같은 꾸밈을 `상태 폴더/scrollback/`(macOS는 `~/Library/Application Support/kkaebi/scrollback/`)에 적고, 켤 때 셸이 뜨기 전에 스크롤백에 놓고 끝에 저장한 시각 줄을 붙입니다. 되살릴 때는 VT 파서를 거치지 않고 셀을 격자에 직접 놓아, 파일에 OSC 52·DCS·BEL이 있어도 실행되지 않고 제어 문자는 공백이 됩니다. **평문으로 저장합니다**(키체인 암호화 없음): 폴더 0700·파일 0600이지만 같은 사용자의 프로그램과 백업은 읽을 수 있고, 화면에 찍힌 비밀번호·토큰이 끄고 켜는 동안 디스크에 남습니다. 칸 4MiB·합 32MiB를 넘으면 오래된 줄부터 버리고, 되살린 뒤·창을 모두 닫고 끈 뒤·설정을 끄고 끈 뒤에 지웁니다. 그림·링크·프롬프트 표시·돌던 프로그램은 되살리지 않습니다 |
| `window-save-state-scrollback-lines` | 0~100000 | `1000` | Kkaebi 키. 칸마다 적는 줄 수의 상한(끝에서부터, 화면 폭에서 접힌 줄은 한 줄로 셈). `0`이면 적지 않습니다. 100000을 넘는 값은 100000으로 읽습니다 |
| `background-opacity` | `0`~`1` | `1` | 기본 바탕색 칸으로 창 뒤가 비칩니다(글자·색 칸은 불투명). 새 창부터 따릅니다. macOS 네이티브 전체 화면에서는 Ghostty처럼 불투명하게 그립니다(전체 화면 Space의 회색 바탕이 비치지 않게). 비네이티브 전체 화면(`macos-non-native-fullscreen`)에서는 투명도를 지킵니다 |
| `background-blur` | `false` / `true` / `0`~`255` / `macos-glass-regular` / `macos-glass-clear` | `false` | macOS만. `background-opacity`가 1보다 작을 때 창 뒤를 흐립니다. `true`는 20, 정수는 세기이고 그대로 흐림 반지름이 됩니다(Ghostty와 같음). 높을수록 흐리지만 너무 높으면 어색하게 그려질 수 있습니다. `background-opacity`가 1 이상이면 흐림이 보이지 않아 창에 걸지 않습니다. 새 창과 설정을 다시 읽을 때 따르고 끄기(`false`·`0`)도 다시 읽을 때 적용됩니다. 퀵 터미널 창도 같습니다. 옛 이름 `background-blur-radius`도 같은 키로 받습니다. **유리 값**(`macos-glass-regular`: 뒤가 흐리게 비치는 보통 유리, `macos-glass-clear`: 더 또렷하게 비치는 맑은 유리)은 macOS 26부터의 유리 효과입니다(Ghostty 1.3). 유리 뷰가 창 전체(제목 막대 밑까지)에 깔려 기본 바탕색×`background-opacity`로 물들고, 기본 바탕색 칸은 유리가 그대로 보이게 투명하게 그립니다(글자·색 칸은 불투명). `background-opacity`가 1이어도 창이 투명 창으로 만들어지고, 값이 낮을수록 뒤가 더 비칩니다. 유리일 때는 보통 흐림을 걸지 않습니다. 유리의 색은 보고 있는 칸의 지금 바탕색(프로그램이 OSC 11로 바꾼 색 포함)을 따릅니다. 유리일 때 배경 그림(`background-image`)은 보이지 않습니다(그림의 알파가 기본 바탕의 알파 0을 따름, Ghostty의 배경 그림 셰이더와 같음). 네이티브 전체 화면과 `toggle_background_opacity`의 불투명에서는 불투명하게 덮습니다. 유리 켜기는 새 창부터 따르고(이미 투명으로 연 창은 설정을 다시 읽으면 바로 따릅니다), 끄기·종류·색은 다시 읽을 때 따릅니다. 제목 막대 단추가 없는 창(`window-decoration = none`, 퀵 터미널, 패널)에도 유리가 달립니다(0.119부터. 그 앞 판에서는 보통 투명 창이었습니다). macOS 26 미만에서는 Ghostty처럼 효과가 없고(흐림도 걸지 않음), macOS 밖에서는 흐림 켬(20)으로 봅니다 |
| `background-opacity-cells` | `true` / `false` | `false` | Ghostty 1.2 값. 켜면 `background-opacity`를 색이 있는 바탕 칸(프로그램이 바탕색을 칠한 칸)에도 적용합니다. 끄면 기본 바탕색 칸만 비칩니다. 고른 영역·커서·탭 막대는 그대로입니다 |
| `link-url` | `true` / `false` | `true` | 화면 글의 URL을 Cmd(Linux는 Ctrl)를 누른 채 위에 있으면 링크로 찾습니다. Ghostty 1.4.0의 `url.zig`와 같은 범위입니다: `https://`·`http://`·`mailto:`·`ftp://`·`file:`·`ssh:`·`git://`·`tel:`·`magnet:`·`ipfs://`·`ipns://`·`gemini://`·`gopher://`·`news:` 주소와, `/`·`./`·`../`·`~/`·`$VAR/`로 시작하는 경로·점이 든 `src/a.rs` 꼴 경로. 한글 같은 넓은 글자에서는 끊습니다("…/a.rs를"). 열 때 `mailto:`(질의 없는 것)·`file`·경로는 바로(경로는 그 칸의 작업 폴더(OSC 7) 기준으로 풀고 `:줄:칸`은 떼지 않음), `ssh:`·`tel:` 같은 스킴과 질의가 든 `mailto:`는 확인 막대에서 한 번 묻고 엽니다(주소가 80칸을 넘거나 창이 좁아 막대에 다 안 들어가거나 사용자 정보(`@`)·비ASCII가 있으면 묻지 않고 열지 않습니다). `false`면 글의 URL은 링크가 아닙니다. OSC 8 링크는 `link-osc8`이 따로 정합니다 |
| `link-url-regex` | 정규식(여러 번 쓸 수 있음) | (없음) | kitty `detect_url_regex`(0.49.2). **보통 URL이 마우스 칸에 없을 때만** 이 정규식들을 적은 순서대로 보고, 마우스 칸에 겹치는 첫 맞음(빈 맞음 제외)을 링크로 삼습니다. 맞은 글이 그대로 주소입니다(`JIRA-123`, `[[:alnum:]_./-]+\.[[:alnum:]]+:[0-9]+`). 접힌 줄은 한 줄로 이어 맞추되 마우스 줄의 위·아래 3줄까지만 봅니다. 문법은 Rust `regex`입니다(kitty는 POSIX 확장이라 `[[:alnum:]]`는 같고 `\d`·`\w`도 됩니다. 역참조와 앞·뒤 보기는 없습니다). 맞추는 시간은 글 길이에 비례하고, 식 하나는 4096바이트·컴파일 결과 1MiB까지, 설정에 16개까지 받습니다. 못 읽거나 상한을 넘는 식은 설정 경고를 내고 그 식만 무시합니다. 빈 값(`link-url-regex =`)은 지금까지 쌓은 식을 비웁니다. `link-url = false`면 이 정규식도 보지 않습니다. 맞은 주소를 여는 규칙은 보통 링크와 같습니다(`classify`: 허용 스킴·경로 규칙·확인 막대). 정규식이 열 수 있는 스킴을 넓히지 못합니다 |
| `hint-regex` | 정규식(여러 번 쓸 수 있음) | (없음) | 힌트 `hints:regex`가 찾는 정규식들(kitty `hints --type regex`, WezTerm `quick_select_patterns`). 식에 이름 무리 `(?P<hint>…)`가 있으면 그 부분만 고르고, 이름 있는 무리가 없고 번호 무리가 있으면 첫 번호 무리만 고릅니다(kitty `--regex` 규칙). 화면에 보이는 칸에서 접힌 줄을 이은 줄 하나씩 맞추고, 맞은 글이 세 글자 미만이면 건너뛰며 맞은 글 끝의 빈 칸은 뺍니다. 같은 자리에 여러 식이 맞으면 설정에서 앞선 식이 이깁니다. 문법·상한은 `link-url-regex`와 같습니다(Rust `regex`, 역참조·앞뒤 보기 없음, 4096바이트·컴파일 결과 1MiB, 16개까지). 못 읽거나 상한을 넘는 식은 설정 경고를 내고 그 식만 무시하며, 빈 값(`hint-regex =`)은 지금까지 쌓은 식을 비웁니다. 식이 하나도 없으면 `hints:regex`는 "설정에 없다"는 알림만 냅니다. 동작 글 안에 정규식을 쓰는 길(`hints:regex=패턴`)은 없습니다(쉼표와 부딪혀 거부) |
| `trigger` | `정규식 => 동작;동작`(여러 번 쓸 수 있음) | (없음) | iTerm2 Triggers의 **안전한 부분집합**입니다. 출력 줄이 정규식에 맞으면 동작을 합니다. 동작은 넷뿐입니다: `highlight:fg=색,bg=색`(맞은 글의 글자색·바탕색, 둘 중 하나만 써도 됨, 색은 `#rrggbb`·X11 이름 같은 설정 색 값), `notify`(데스크톱 알림: 제목은 그 칸의 제목, 본문은 **맞은 글**을 200글자로 자르고 제어 문자·글 순서를 바꾸는 서식 문자를 지운 것, `desktop-notifications = false`면 뜨지 않음), `bell`(벨. `bell-features`를 그대로 따름), `attention`(보고 있지 않은 칸의 탭에 안 읽음 표시, 소리·알림 없음). 예: `trigger = (?i)error:.* => highlight:fg=#ffffff,bg=#aa0000;notify`, `trigger = [Pp]assword: => attention;bell`. `=>`는 맨 뒤의 것에서 가르고(정규식 안에 `=>`가 있어도 됨), 정규식 앞뒤 공백은 지웁니다(공백이 필요하면 `[ ]`·`\x20`). 대소문자 무시는 `(?i)`. **화면에 찍힌 글을 입력으로 바꾸는 동작은 영구히 없습니다**(글 보내기·명령 실행·프로필 바꾸기·파일 열기, iTerm2의 Send Text·Run Command 등): 그 이름을 쓰면 이유와 함께 거절합니다. 정규식은 한 줄 안에서만 맞추고(여러 줄 없음), 문법과 상한은 `link-url-regex`와 같습니다(역참조·앞뒤 보기 없음, 4096바이트·컴파일 결과 1MiB). 트리거는 15개까지 받습니다. 알림·벨·탭 표시는 **새로 찍힌 줄과 쓰는 중인 줄**에서만 냅니다: 읽기 한 번이 끝날 때마다 새 줄을 보고(한 번에 512줄까지, 그보다 많이 밀려 나간 줄은 건너뜀), 줄 하나는 4096글자까지 봅니다. 개행 없는 `Password: ` 프롬프트도 한 번 맞고 줄이 끝나도 다시 알리지 않습니다(같은 줄·같은 규칙은 한 번). 읽기 한 번 안에서 알림은 하나로 모으고, 알림은 처음 3개 뒤로 10초에 하나씩, 벨은 1초에 하나까지입니다. 대체 화면(vim 등)의 출력은 보지 않고, 설정을 다시 읽을 때 이미 화면에 있던 줄은 다시 알리지 않습니다. 강조는 알림과 달리 **지금 보이는 글**에 매번 덧칠합니다(격자는 바꾸지 않음, 고른 칸·찾기 맞음·마커가 앞서고 같은 자리에서는 앞 트리거가 이김, 줄이 접히면 접힌 줄마다 따로 맞춤). 못 읽는 줄은 설정 경고를 내고 그 줄만 무시하며, 빈 값(`trigger =`)은 지금까지 쌓은 트리거를 비웁니다. iTerm2와 다른 점: `Instant` 표시가 없고(개행 없는 줄도 늘 봄), 같은 줄의 되풀이 맞음을 한 번으로 셉니다(iTerm2 문서는 적지 않았음) |
| `link-osc8` | `true` / `false` | `true` | Ghostty 1.4 키. `false`면 OSC 8 하이퍼링크를 강조·주소 띠·복사·열기 모두 하지 않고 보통 글로 둡니다 |
| `link-previews` | `true` / `false` / `osc8` | `true` | Cmd를 누른 채 링크 위에 있을 때 창 왼쪽 아래에 실제 주소 띠를 보입니다. `false`면 띠가 없고(밑줄과 열기는 그대로), `osc8`이면 OSC 8 링크에만 보입니다. `false`는 열기 전에 주소를 보는 보장을 약하게 합니다(SECURITY.md) |
| `command-marks` | `true` / `failed` / `false` | `true` | 셸 통합(OSC 133)이 알린 명령의 결과를 프롬프트 줄 왼쪽 끝(첫 칸 열의 왼쪽 가장자리)에 가는 세로 막대로 보입니다. 실패(종료 코드 0이 아님)는 팔레트 빨강, 성공은 팔레트 초록을 바탕에 섞은 눅은 색이고, 막대 위에 마우스를 올리면 창 왼쪽 아래 띠에 종료 코드와 걸린 시간이 나옵니다. `failed`면 실패한 명령만, `false`면 아무것도 보이지 않습니다. 격자 칸과 커서 자리는 바뀌지 않으며(막대는 첫 칸의 왼쪽 2~4픽셀을 덮습니다), 대체 화면·셸 통합이 없는 칸·종료 코드를 알리지 않은 명령에는 그리지 않습니다. 기본을 켬으로 둔 이유는 화면의 글자를 하나도 바꾸지 않고, 셸 통합이 없으면 아무것도 보이지 않기 때문입니다(Ghostty·kitty에는 없는 키) |
| `link` | 정규식 | 없음 | Ghostty에서도 아직 쓸 수 없는 키입니다. 받기만 하고 경고를 남기며 링크를 더하지 않습니다 |
| `palette-generate` | `true` / `false` | `false` | Ghostty 1.3 값. 16~255번 색을 기본 16색과 바탕·글자색에서 만듭니다(CIELAB 3선형 보간 6x6x6 정육면체와 회색 24단계). `palette = 100=#...`로 직접 정한 번호는 덮어쓰지 않습니다. 끄면 xterm 표 그대로입니다 |
| `palette-harmonious` | `true` / `false` | `false` | Ghostty 1.3 값. `palette-generate`일 때, 밝은 테마(글자색이 바탕보다 어두움)에서 바탕·글자색을 맞바꾸지 않습니다. 기본(끔)은 맞바꿔서 16번이 어둡고 231번이 밝은 옛 순서를 지킵니다. 어두운 테마에서는 차이가 없습니다. `palette-generate`가 꺼져 있으면 아무 일도 하지 않습니다 |
| `background-image` | PNG·JPEG 파일 경로(`~/`, 상대 경로는 설정 파일 폴더 기준), 빈 값이면 없음 | (없음) | 창 바탕에 그림을 깝니다. 기본 바탕색 칸과 여백에만 보이고, 색 바탕 칸은 그 색으로 덮습니다. 한 변 10000px·파일 64MiB까지 |
| `background-image-opacity` | 0 이상 | `1` | 그림 불투명도. 1보다 크면 `background-opacity`보다 진하게 보입니다(그림 알파 = 값 × 바탕 불투명도, 1에서 자름) |
| `background-image-position` | `top-left` `top-center` `top-right` `center-left` `center` `center-right` `bottom-left` `bottom-center` `bottom-right` | `center` | 그림 자리 |
| `background-image-fit` | `contain` `cover` `stretch` `none` | `contain` | 맞추기: 다 보이게 / 빈 곳 없이 덮게 / 늘려서 / 원래 크기 |
| `background-image-repeat` | `true` `false` | `false` | 놓은 자리에서 사방으로 이어 깝니다 |
| `alpha-blending` | `native` / `linear` / `linear-corrected` | `native` | 투명도가 있는 글자(가장자리의 반투명 픽셀과 이모지)를 섞을 색 공간입니다(Ghostty 1.1). `native`는 sRGB 값 그대로 섞어 지금까지의 화면과 같습니다. `linear`는 선형 공간에서 섞어 빨강 글자/초록 바탕 같은 짝에서 가장자리가 어두워지는 것이 없어지지만 어두운 글자는 가늘고 밝은 글자는 굵어 보입니다. `linear-corrected`는 `linear`에 Ghostty와 같은 덮음 정도 보정(글자·바탕 밝기에서 sRGB로 섞은 밝기를 구해 그 밝기에 맞게 알파를 다시 구함)을 더해 `native`와 거의 같은 굵기로 보이게 합니다. **GPU 길에서만 적용합니다**: CPU 길(`BT_GPU=0` 등)은 늘 `native`로 그리고, 그때 이 키가 `native`가 아니면 로그에 경고를 남깁니다. 설정을 다시 읽으면 열려 있는 GPU 창도 다음 프레임부터 바뀝니다. 글자만 선형으로 섞고 칸 바탕·커서·밑줄·고른 영역·층(그림, 탭 막대 등)은 지금처럼 sRGB 값으로 섞습니다. 사용자 셰이더(`custom-shader`)가 도는 동안에는 `native`로 그리고, 셰이더가 받는 색은 이 키와 관계없이 sRGB 값입니다. 투명 창에서는 글자 바탕을 곱한 알파 값 그대로 읽어 섞습니다(재지 않음) |
| `text-composition-strategy` | `none` / `legacy` / `platform` / `감마` / `감마 명암` | `none` | 글자가 바탕에 섞이는 덮음 곡선입니다(kitty `text_composition_strategy`). `none`(기본)은 곡선을 걸지 않아 지금까지의 글자 픽셀과 같습니다. `legacy`는 `none`과 같은 뜻으로 받습니다(kitty의 `legacy`는 sRGB 값으로 섞던 옛 방식을 선형 틀에서 흉내 내는 것이라, 기본 `alpha-blending = native`에서는 결과가 같습니다). `platform`은 kitty의 macOS 값 `1.7 30`입니다(kitty는 Linux에서는 `1.0 0`이지만 여기서는 어느 OS에서나 `1.7 30`). 수 하나는 감마(0.01 이상, 클수록 어두운 글자가 굵어짐), 둘은 감마와 추가 명암 퍼센트(0~100)입니다. 범위 밖은 kitty처럼 잘라 씁니다. 식은 kitty `cell.slang`과 같습니다: `덮음' = clamp(lerp(덮음, 덮음^(1/감마), (1 - 글자밝기 + 바탕밝기) × 0.5) × (1 + 명암/100), 0, 1)`, 밝기는 sRGB 값에 `0.2126·0.7152·0.0722`를 곱해 더한 값입니다. 그래서 흰 바탕의 검은 글자는 곡선을 다 받고 어두운 바탕의 흰 글자는 명암만 받습니다. `alpha-blending`과 함께 쓰면 이 곡선을 먼저 걸고, 그 덮음으로 섞는 공간(`native`·`linear`)이나 `linear-corrected`의 보정을 이어서 합니다. CPU·GPU 길 모두 따릅니다(바탕은 CPU 길은 글리프가 얹히는 자리의 지금 픽셀, GPU 길은 칸 바탕색). 색 글리프(이모지)·밑줄·커서는 곡선을 받지 않습니다. 설정을 다시 읽으면 열려 있는 GPU 창도 다음 프레임부터 바뀝니다. 기본을 바꾸지 않았고, 실제 창에서 `platform`이 어떻게 보이는지는 아직 사람 눈으로 견주지 않았습니다 |
| `window-colorspace` | `display-p3` / `srgb` | `display-p3` | macOS. `display-p3`는 화면 색 공간으로 그대로 넘겨 빠르고(색은 맞추지 않음), `srgb`(Ghostty 기본)는 테마 색을 sRGB 값 그대로 맞춥니다. GPU 길(macOS 기본)에서는 창의 `CAMetalLayer`에 sRGB 색 공간을 직접 달아 합성기가 sRGB에서 화면으로 맞추게 합니다(중간 텍스처가 없습니다. 100×30칸 창(1608×1058px)의 footprint가 전 길 96~103MB에서 81~86MB로 줄었고 한 기기·한 번씩 네 쌍을 잰 값입니다. 속도는 재지 않았습니다). 레이어를 찾지 못하거나 달지 못하면 전처럼 surface를 Display P3로 열고 마지막 패스에서 sRGB 값을 Display P3 값으로 바꿔 맞추며(창마다 중간 텍스처 창 크기 × 4바이트, 2000×1360에서 약 10.9MB, footprint 약 +13.6MB, ADR-047), 그 길도 안 되면(surface가 Display P3를 주지 않으면) `GPU 길을 쓰지 못해 CPU 길로 그린다`를 남기고 CPU로 그립니다. CPU 길(`BT_GPU=0`)에서는 전처럼 프레임마다 약 10~15ms가 더 듭니다(실험 E3). 창을 열 때 정해지므로 설정을 다시 읽어 값을 바꿔도 열려 있는 창은 그대로이고 새 창부터 따릅니다. 두 값 모두 IOSurface에 해당 색 공간을 붙여 올립니다(#346, 실제 창에서 색은 아직 보지 않음) |
| `unfocused-split-opacity` | `0.15`~`1` | `0.7` | 화면을 나눴을 때 고르지 않은 칸의 불투명도. 낮을수록 흐립니다 |
| `unfocused-split-fill` | 색 값 | 바탕색 | 고르지 않은 칸을 덮는 색 |
| `split-divider-color` | 색 값 | 바탕색과 글자색 사이 | 칸 사이 경계선 색 |
| `window-border-width` | 길이(`0.5pt`·`2px`, 단위가 없으면 pt) | 정하지 않음 | 칸 테두리 두께(kitty `window_border_width`). 정하지 않으면 칸 경계선을 지금처럼 그립니다(배율 1픽셀 안팎). pt는 화면 배율을 곱해 반올림하고 0보다 크면 한 픽셀은 남깁니다. 음수는 0, `0`이면 테두리도 칸 사이 틈도 없습니다. 최소 테두리에서는 칸 사이 틈이 `2 × 두께`입니다(칸마다 자기 쪽 절반을 그립니다). 그래서 두께를 정하면 칸 크기가 지금과 달라지고 PTY 크기가 바뀝니다 |
| `draw-minimal-borders` | `true` / `false` | `true` | `true`는 이웃 칸과 맞닿은 쪽만, `false`는 칸마다 둘레 전체에 두릅니다(kitty `draw_minimal_borders`). 전체 테두리는 칸 사이 틈이 없고(이웃 칸 테두리가 맞붙음) 글자 자리가 두께만큼 줄어듭니다. 칸이 하나뿐이면 `draw-window-borders-for-single-window`가 켜져야 그립니다 |
| `window-border-radius` | 길이(`6px`·`4pt`) | `0pt` | 전체 테두리의 모서리 반지름(kitty `window_border_radius`, kitty 0.49.0에서 생김). **`draw-minimal-borders = false`일 때만** 뜻이 있고 최소 테두리에서는 무시합니다. kitty 셰이더(`rounded_rect.slang`)와 같은 식으로 가장자리를 부드럽게 그립니다(그래서 1픽셀 두께는 옅게 보입니다). kitty는 둥근 선이 모서리 글자 칸을 덮을 수 있다며 패딩으로 비키라고 안내하지만, 여기서는 곡선이 글자 자리를 덮지 않게 글자 자리를 두께보다 조금 더(반지름 6px·두께 1px이면 3픽셀) 줄입니다 |
| `draw-window-borders-for-single-window` | `true` / `false` | `false` | 칸이 하나여도 전체 테두리를 두릅니다(kitty `draw_window_borders_for_single_window`). 창이 앞에 있으면 고른 색, 뒤로 가면 안 고른 색입니다. 크게 보기 중의 칸도 한 칸으로 셉니다 |
| `active-border-color` | 색 값 / `none` | 정하지 않음 | 고른 칸의 테두리 색(kitty `active_border_color`). 정하지 않으면 `split-divider-color`(없으면 지금 기본 경계선 색)라 고른 칸이 달라 보이지 않습니다. `none`이면 고른 칸도 안 고른 칸 색으로 그립니다. kitty 기본 초록(`#00ff00`)을 쓰지 않습니다 |
| `inactive-border-color` | 색 값 | 정하지 않음 | 고르지 않은 칸의 테두리 색(kitty `inactive_border_color`). 정하지 않으면 `split-divider-color`. kitty 기본 `#cccccc`를 쓰지 않습니다 |
| `bell-border-color` | 색 값 | 정하지 않음 | 키를 받지 않는 동안 벨이 울린 칸의 테두리 색(kitty `bell_border_color`). 그 칸을 고르면(창이 앞일 때) 돌아갑니다. 정하지 않으면 `inactive-border-color`와 같습니다. kitty 기본 `#ff5a00`을 쓰지 않습니다. `bell-features = border`의 노란 띠와는 따로입니다 |
| `mouse-reset-on-shell` | `true` / `false` | `true` | Kkaebi 키. 프로그램이 마우스 모드를 켠 채 끝나 셸로 돌아오면 끈다([문제 해결 1](troubleshooting.md#1-셸에-351535m35832m가-쏟아지고-command-not-found가-줄줄이-뜬다)) |

칸 테두리 키(`window-border-width`부터 `bell-border-color`까지, #915)는 kitty 키를 `-`로 이어 받습니다. **`split-divider-color`와 함께 있을 때**: 칸 테두리 키로 정한 역할(고른 칸·안 고른 칸·벨)은 그 색이 이기고, 정하지 않은 역할은 `split-divider-color`(없으면 바탕색과 글자색 사이)를 씁니다. 칸 테두리 키를 하나도 정하지 않으면 지금까지처럼 `split-divider-color`로 경계선만 그립니다(픽셀이 같습니다). 칸 바깥 여백(`window_margin_width`)과 테두리 끌어 크기 바꾸기는 받지 않습니다(경계선 끌기는 그대로). kitty는 `window_margin_width`가 0이 아니면 최소 테두리를 무시하고 전체 테두리를 그리지만 여기에는 그 키가 없습니다.

### 받기만 하고 쓰지 않는 Ghostty 키

경고 없이 넘깁니다: `auto-update`, `gtk-titlebar` 등. 그 밖의 키는 경고합니다. 값은 확인하지 않고 그대로 넘깁니다. 키와 이유:

| 키 | 이유 |
|---|---|
| `macos-shortcuts` | 단축어(App Intents)는 앱 꾸러미와 Objective-C 클래스 정의가 필요한데 지금 Kkaebi에는 그 기능이 없습니다 |
| `macos-icon-frame` `macos-icon-ghost-color` `macos-icon-screen-color` | `macos-icon = custom-style` 전용입니다. 그 그림 틀(유령·화면 그라데이션)이 Kkaebi에 없습니다 |
| `class` `x11-instance-name` `language` | GTK·X11 전용입니다 |
| `gtk-custom-css` `gtk-horizontal-tab-scroll` `gtk-opengl-debug` `gtk-quick-terminal-layer` `gtk-quick-terminal-namespace` `gtk-tabs-inverted` `gtk-tabs-location` `gtk-titlebar-hide-when-maximized` `gtk-titlebar-style` `gtk-toolbar-style` `gtk-wide-tabs` | GTK 전용입니다(`gtk-titlebar`·`gtk-single-instance`는 앞서 받기만 하던 것) |
| `linux-cgroup` `linux-cgroup-memory-limit` `linux-cgroup-processes-limit` `linux-cgroup-hard-fail` `async-backend` | 리눅스 전용입니다(cgroup, epoll·io_uring 고르기). macOS는 kqueue 하나입니다 |
| `quick-terminal-keyboard-interactivity` | Wayland 레이어 셸 전용입니다 |
| `freetype-load-flags` | Ghostty의 FreeType 글꼴 옵션입니다. Kkaebi는 글꼴을 FreeType이 아니라 swash(순수 Rust)로 그려서 하는 일이 없습니다 |
| `scrollback-compression` | Ghostty 화면 엔진이 쉬는 동안 스크롤백 페이지를 압축하는 옵션입니다. Kkaebi의 VT 엔진은 줄을 칸 배열로 들고 있어 그 단계가 없습니다. 스크롤백이 쓰는 메모리는 위 `scrollback-limit-bytes` 줄에 적었습니다 |

## 팔레트 항목

`command-palette-entry`는 Ghostty 1.2와 같은 문법입니다. `title`과 `action`은 꼭 있어야 하고 `description`은 고릅니다. 필드는 쉼표로 나누고 필드 사이 공백은 무시합니다. `action`은 `keybind`의 동작과 같은 글입니다. 값에 쉼표가 있으면 큰따옴표로 감쌉니다(`\"` `\\` `\n` `\t` 이스케이프).

```
command-palette-entry = title:Reset Font Style, action:reset_font_size
command-palette-entry = title:"Git, 상태", action:"text:git status\r", description:셸에 보내기
command-palette-entry = clear          # 기본 항목을 모두 지우기(이 줄 뒤에 쓴 항목만 남음)
```

- 사용자 항목은 기본 항목 뒤에 붙습니다. 팔레트에서는 `title`로 찾고, 동작 이름과 `description`으로도 찾습니다. 기본 항목의 이름은 바꾸지 않습니다.
- 읽지 못하는 줄과 풀지 못하는 동작은 경고를 남기고 그 항목만 건너뜁니다. `unbind`는 항목의 동작이 될 수 없습니다.
- 팔레트에는 열린 모든 창의 칸마다 `Focus: 제목` 항목이 함께 보이고, 고르면 그 창을 앞으로 가져와 그 칸으로 갑니다(Ghostty 1.4 `jumpOptions`). 제목은 탭·창 제목 덮어쓰기 → 탭 줄에 보이는 칸 이름(사람 제목 → 프로그램 제목 → 전경 프로세스 이름) 차례이고 화면에 보이는 글 거름을 지납니다. 이름 뒤에 흐리게 현재 폴더(OSC 7, 홈은 `~`)가 붙고 제목에 이미 들어 있으면 없으며 그 폴더 글로도 찾습니다. 항목은 기본·사용자 항목과 함께 이름순입니다(대소문자 무시, `:`가 공백보다 앞). 칸이 많을 때를 위해 항목은 100개까지만 만듭니다(어림값이고 잰 값이 아닙니다). 고른 탭 색을 팔레트 항목의 아이콘으로 보이는 것(Ghostty `jumpOptions`의 색 아이콘)은 아직 없습니다. 실제 창에서는 아직 확인하지 않았습니다.
- 팔레트를 열면 Ghostty처럼 아무 줄도 고르지 않습니다(Enter는 아무 일도 하지 않음). 글자를 치면 첫 줄을 고르고, 친 글을 다 지우면 다시 고르지 않으며, 위·아래 화살표는 끝에서 반대쪽 끝으로 돕니다(Ghostty `CommandPalette.swift`).

## 키 묶음

Ghostty와 같은 문법입니다. 기본 묶음 위에 차례로 얹고, 같은 트리거는 나중 것이 이깁니다.

```
keybind = super+shift+n=new_tab
keybind = super+t=unbind              # 기본 묶음 지우기
keybind = ctrl+alt+g=text:git status\r # 글 보내기(\n \r \t \e \xHH)
keybind = clear                       # 기본 묶음을 모두 지우기
keybind = global:ctrl+backquote=toggle_quick_terminal  # 앱이 뒤에 있어도 듣는 전역 단축키
keybind = ctrl+a>n=new_window         # 키 순서: ctrl+a를 누르고 n
keybind = ctrl+a>ctrl+a=text:\x01     # 앞 키 자체를 보내고 싶을 때
keybind = ctrl+b=activate_key_table:nav  # 키 테이블: ctrl+b를 누르면 nav 테이블을 켬
keybind = nav/h=goto_split:left
keybind = nav/escape=deactivate_key_table
```

- 수식 키: `super`(`cmd`·`command`) `ctrl`(`control`) `alt`(`opt`·`option`) `shift`. 대소문자(`SHIFT+a`)와 `+` 둘레 공백(`shift + a`)은 가리지 않습니다(Ghostty보다 넓게 받음: Ghostty는 오류). 같은 수식 키를 겹치면 경고입니다(Ghostty와 같음). 수식 키 뒤에 키를 하나 씁니다. 키를 수식 키 앞에 써도 됩니다(`a+shift`).
- 키 이름(Ghostty 1.4.0과 같은 해석):
  - 글자 한 개(`a`, `ö`, `1`, `=`). 대문자는 소문자로 접습니다.
  - Ghostty 키 이름(`digit_1`, `equal`, `minus`, `bracket_left`, `arrow_up`, `page_up`, `enter`, `f1`~`f25`, `caps_lock`, `print_screen`, `pause`, `context_menu`, `numpad_0`~`numpad_9`, `numpad_enter`, `media_play_pause`, `audio_volume_up` 등).
  - 같은 이름의 W3C 꼴(`KeyA`, `Digit1`, `ArrowUp`, `BracketLeft`, `NumpadEnter`, `ShiftLeft`). 대소문자를 가려 `Keya`는 경고합니다.
  - Ghostty 1.1 호환 이름(`zero`~`nine`, `plus`, `apostrophe`, `grave_accent`, `left_bracket`, `up`, `kp_0`~`kp_9`, `kp_enter`, `left_shift`, `physical:zero` 등).
  - Ghostty보다 넓게 받는 것: 옛 별칭 `return`·`esc`·`pageup`·`pagedown`과 대소문자가 다른 이름(`Enter`). 모르는 이름(`foo`)은 경고하고 건너뜁니다.
  - `+` 글자는 `ctrl++`처럼 `+` 뒤에 `+`를 씁니다(`plus`도 같음).
  - `=`는 `equal`과 같은 키이고, 키가 `=`인 묶음은 `==ignore`, `ctrl+==text:=`로 씁니다(트리거 뒤 첫 `=`로 나누되 바로 뒤에 `+`나 `=`가 있는 `=`는 트리거의 것으로 봅니다).
  - 글자 키는 물리 자리가 아니라 눌러 나온 글자로 맞추므로 `key_a`·`KeyA`는 `a`와 같습니다.
  - 숫자 패드 키(`numpad_1`, `kp_1`)는 숫자 패드에서 누른 키에만 맞고, `1`처럼 글자로 쓴 묶음은 숫자 패드에서도 맞습니다. 물리 이름으로 묶은 것이 있으면 그것이 먼저입니다.
  - 눌러서 만들 수 없는 이름(`shift_left` 같은 수식 키 이름, `intl_*`, 숫자 패드 방향키)은 읽기만 합니다.
- 접두사(`all:` `global:` `unconsumed:` `performable:`)를 같은 것끼리 겹쳐 쓰면(`all:all:a`) 경고입니다.
- 한글처럼 글자 키가 라틴 글자가 아닌 입력 소스(macOS): `ctrl`이나 `super`가 붙은 글자 키는 macOS 자판의 ⌘ 층 글자로 맞춥니다(macOS 메뉴 단축키가 쓰는 글자). 그래서 한글 2벌식에서도 ⌘T는 `super+t`, ⌃A는 `ctrl+a`입니다. `ctrl`·`super` 없이 누른 글자 키는 입력기가 조합으로 가져가므로 한 키 묶음(`a=…`)에는 오지 않습니다. 키 순서의 둘째 키부터는 한글에서도 듣습니다(`ctrl+a>n`의 `n`): 앞 키가 잡혀 다음 키를 기다리는 동안 그 창의 입력기를 잠시 끄고 글자 키를 ⌘ 층 글자로 읽습니다. 순서가 끝나면 입력기를 다시 켭니다. 자판의 글자 그대로(`super+ㅅ`) 묶을 수는 없습니다.
- 동작의 값(Ghostty와 같음): 값이 없는 동작에 콜론을 붙이면(`ignore:A`, `new_tab:x`, `quit:1`) 설정 경고입니다. 글 값 동작(`csi`·`esc`·`text`·`search`)은 콜론이 꼭 있어야 하고(`csi`만 쓰면 경고, 빈 글은 `csi:`), 정수·실수 값(`jump_to_prompt`·`increase_font_size`·`scroll_page_lines`·`goto_tab` 등)은 틀리거나 범위를 넘으면 경고이며 NaN·무한은 받지 않습니다. 전부터 뜻이 분명했던 꼴은 Ghostty보다 넓게 계속 받습니다: `set_surface_title`·`set_tab_title`·`set_window_title`의 콜론 없는 꼴(제목 지우기, Ghostty는 오류), 값 없는 `increase_font_size`·`decrease_font_size`(1pt, Ghostty는 오류), 값 없는 `jump_to_prompt`(-1, Ghostty는 오류). 값을 생략할 수 있는 것은 기본값이 있는 `new_split`(auto)·`copy_to_clipboard`(mixed)·`close_tab`(this)·`open_config`(os_open)뿐입니다.
- 명령 팔레트가 보이는 단축키: 같은 동작에 키가 여럿이면 가장 나중에 정한 키이고(순서 `a>b`는 첫 키), `performable:` 묶음은 뺍니다(Ghostty `getTrigger`).
- 키 순서(`ctrl+a>n`, Ghostty와 같은 문법): 앞 키를 누르면 다음 키를 기다립니다. 시간 제한은 없습니다. 순서에 묶이지 않은 키를 누르면 그때까지 누른 키를 모두 프로그램에 그대로 보냅니다(`ctrl+a` `x` → `^A` `x`). 겹치는 묶음은 나중 것이 이깁니다(`ctrl+a=…` 뒤에 `ctrl+a>n=…`을 쓰면 `ctrl+a`는 앞 키가 됩니다). 명령 팔레트에는 키 순서를 보이지 않습니다.
- 접두사(Ghostty와 같은 문법, 겹쳐 쓸 수 있고 순서는 상관없음: `unconsumed:performable:ctrl+c=copy_to_clipboard`):
  - `unconsumed:` 동작을 하고 그 키도 프로그램에 보냅니다(기본은 키를 먹음). 키 순서의 마지막 키에서는 그 키만 보내고, 앞 키는 이미 순서에 먹힌 것으로 봅니다.
  - `performable:` 동작을 할 수 있을 때만 키를 먹습니다. 할 수 없으면 묶이지 않은 키처럼 프로그램에 보냅니다. 할 수 없는 때: `copy_to_clipboard`·`adjust_selection`·`write_selection_file`은 고른 글이 없을 때, `paste_from_clipboard`는 클립보드에 글이 없을 때, `paste_from_selection`은 선택 클립보드에 글이 없을 때, `copy_url_to_clipboard`는 마우스 아래 링크가 없을 때, `end_search`는 찾기 막대가 닫혀 있을 때. 다른 동작은 늘 할 수 있는 것으로 봅니다.
  - `all:` 모든 칸에 겁니다. Kkaebi에서는 `text:`·`csi:`·`esc:`만 열린 모든 칸에 보내고, 나머지 동작은 지금 칸·창에만 합니다. `all:` 묶음은 늘 키를 먹고(`unconsumed:`가 있어도), `performable:`은 효과가 없으며, 키 순서를 쓸 수 없습니다(Ghostty와 같음).
  - `global:`은 위와 같고, 함께 쓴 다른 접두사는 받기만 하고 쓰지 않습니다.
- `catch_all`: 다른 묶음에 걸리지 않은 모든 키에 맞는 트리거입니다(`catch_all=ignore`). `ctrl+catch_all`처럼 수식 키를 붙이면 그 수식 키가 같은 키에 맞고(없으면 수식 키가 붙은 키도 수식 없는 `catch_all`로 넘어감), 키 순서 안에서도 쓸 수 있습니다(`ctrl+a>catch_all=ignore`: `ctrl+a` 다음에 `n` 같은 묶인 키가 아닌 것을 누르면 아무 일도 없이 먹음). 정확히 묶인 키가 늘 먼저이고, `ctrl+a>n` 같은 순서가 있으면 `catch_all`이 있어도 `ctrl+a`는 순서의 앞 키입니다. 순서 중에 묶이지 않은 키가 `catch_all=ignore`에 맞으면 앞 키까지 순서 전체를 버립니다. 수식 키만 누른 것에는 맞지 않습니다.
- `ignore`: 키를 먹고 아무것도 하지 않습니다(프로그램에도 보내지 않음).
- 키 테이블(Ghostty 1.3과 같은 문법): `keybind = 이름/트리거=동작`은 `이름` 테이블에 묶습니다. 테이블은 `activate_key_table:이름`으로 켜기 전에는 쓰지 않습니다(복사 모드·vim 모드 같은 모달 입력용). 이름에는 `/` `=` `+` `>`를 쓸 수 없습니다. 이름 앞의 `/`는 `=` 앞에 있을 때만 나눔 자리라서 `ctrl+/=…`, `/=…`, `x=text:/a`는 그대로 키 묶음입니다. 테이블 안에서도 접두사(`performable:` 등), `catch_all`, 키 순서(`nav/g>g=scroll_to_top`)를 씁니다. `global:`은 테이블 안에서 경고하고 건너뜁니다. `이름/`(묶음 없이)는 그 테이블을 만들고 비웁니다. `keybind = clear`는 테이블도 지웁니다. 한 번에 켜 둘 수 있는 테이블은 Ghostty처럼 8개까지입니다.
- 한 키에 여러 동작(`chain=`, Ghostty 1.4와 같은 문법): `keybind = chain=동작`은 **바로 앞에 정한 키 묶음**에 동작을 덧붙입니다. 누르면 첫 동작부터 차례로 실행합니다.
  - 예: `ctrl+a=new_window` 다음 줄에 `chain=goto_split:left`를 쓰면 `ctrl+a`가 새 창을 연 뒤 왼쪽 칸으로 옮깁니다.
  - 여러 줄을 이어 쓸 수 있고, 앞 묶음의 접두사(`global:`·`unconsumed:`·`performable:`·`all:`)와 키 순서(`ctrl+a>n`)·키 테이블이 전체에 그대로 적용됩니다. 키 테이블 묶음(`nav/h=…`) 다음의 `chain=…`은 그 테이블 묶음에 붙고, chain 줄에는 `nav/`를 붙이지 않습니다.
  - 하나가 할 수 없는 동작이어도 나머지는 하고, `performable:` 묶음은 동작 중 하나라도 할 수 있으면 키를 먹습니다.
  - 설정 경고이고 그 줄만 버립니다(앞 묶음은 그대로): 앞 묶음이 없는 chain, 바로 앞이 `unbind`·`keybind = clear`·`이름/`인 chain, `chain=unbind`, `global:chain=…` 같은 접두사 붙은 chain, `a>chain=…`처럼 키 순서 안의 chain, `이름/chain=…`.
  - 잘못된 줄(읽지 못한 동작 등)은 앞 묶음을 바꾸지 않으므로 그 다음 chain은 여전히 직전의 올바른 묶음에 붙습니다.
  - 동작이 덧붙은 묶음은 명령 팔레트가 보이는 단축키에서 빠집니다(Ghostty와 같음). `+list-keybinds`와 `+show-config`는 쓴 줄 그대로 보이고 chain 줄은 앞 묶음 줄 바로 뒤에 나옵니다.
  - 키를 찾는 순서는 맨 위 테이블 → 그 아래 테이블 → … → 기본 묶음입니다. 안쪽 테이블에 없는 키는 바깥으로 내려가므로 기본 묶음은 그대로 쓸 수 있고, 안쪽에서 `catch_all=ignore`로 막을 수 있습니다. 키 순서의 앞 키가 잡힌 층에서만 다음 키를 찾고, 순서가 깨져도 테이블은 켜진 채입니다(쌓은 키는 프로그램에 보냅니다).
  - `activate_key_table:이름`: 테이블을 쌓습니다. 없는 테이블이거나 이미 맨 위 테이블이면 아무 일도 없습니다(없는 이름이면 로그에 남김). `A -> B -> A`는 되지만 `A -> B -> B`는 안 됩니다.
  - `activate_key_table_once:이름`: 그 테이블의 묶음을 처음 쓰면(`catch_all` 포함) 저절로 빠집니다. 맨 위일 때만 빠지고, 맨 위가 아니면 맨 위가 될 때까지 그대로입니다. 테이블에 없어 기본 묶음으로 내려간 키는 쓴 것으로 치지 않습니다.
  - `deactivate_key_table`: 맨 위 테이블 하나를 내립니다. `deactivate_all_key_tables`: 모두 내립니다.
  - `end_key_sequence`: 진행 중인 키 순서를 끝내고, 이 키를 뺀 앞 키들만 프로그램에 보냅니다(`ctrl+w>escape=end_key_sequence`는 `^W`를 보내고 끝). 순서 밖에서는 키만 먹습니다.
  - `performable:`을 붙인 테이블 동작은 할 수 있을 때만 키를 먹습니다(없는 테이블, 이미 맨 위인 테이블, 켜진 테이블이 없을 때의 내리기, 진행 중인 순서가 없을 때의 `end_key_sequence`는 할 수 없음).
  - 지금 켜진 테이블을 화면에 보이지 않습니다. 설정을 다시 읽어 없어진 테이블은 켜져 있어도 건너뜁니다.
- macOS가 아니면 기본 묶음의 `super`는 `ctrl+shift`로 바뀝니다(위 표에서 `(macOS)`라고 적은 묶음은 macOS에만 있습니다).
- 기본 묶음에 걸린 키는 프로그램에 가지 않습니다. 예전처럼 프로그램이 받게 하려면 `keybind = ctrl+tab=unbind`처럼 `unbind`로 지웁니다(`ctrl+shift+tab`·`super+enter`·`escape`·`shift+arrow_left`도 같음). 어떤 키가 기본으로 묶였는지는 `kkaebi +list-keybinds --default`로 봅니다.
- macOS 기본 묶음에는 Ghostty의 "자연스러운 글 편집"이 있습니다: `super+arrow_right`=`text:\x05`(줄 끝), `super+arrow_left`=`text:\x01`(줄 처음), `super+backspace`=`text:\x15`(줄 지우기), `alt+arrow_left`=`esc:b`, `alt+arrow_right`=`esc:f`(단어 이동). `macos-option-as-alt`와 상관없이 Option+←·→가 이 묶음을 탑니다. `keybind = alt+arrow_left=unbind`로 지우면 키는 xterm 바이트(`ESC[1;3D`)로 갑니다.
- `global:` 접두사를 붙이면 시스템 전역 단축키가 됩니다(Ghostty와 같은 문법). 다른 앱이 앞에 있어도 듣습니다. 기본 전역 묶음은 없습니다. 다른 앱이 이미 잡은 조합이면 경고를 남기고 건너뜁니다.


`copy_to_clipboard`의 형식(Ghostty와 같습니다):

- `plain`: 글만. 지금까지의 복사와 바이트가 같습니다.
- `vt`: 색·굵기·밑줄이 이스케이프 시퀀스로 남은 글(text/plain). 바탕·글자 기본색은 OSC 10·11로 앞에 붙습니다.
- `html`: HTML만(text/html). 바탕·글자 기본색도 감싸는 태그에 넣습니다.
- `mixed`(기본): 글(text/plain)과 HTML(text/html)을 함께 담습니다. 이 HTML에는 바탕·글자 기본색을 넣지 않습니다(붙이는 쪽 편집기 바탕과 어울리게). 받는 앱이 알맞은 쪽을 골라 붙입니다. 오른쪽 클릭 복사(`right-click-action = copy`·`copy-or-paste`, 메뉴의 복사)와 `copy-on-select`가 시스템 클립보드로 보내는 복사도 `mixed`입니다.

HTML 형식:

- `<div style="font-family: monospace; white-space: pre;">` 안에 칸의 꾸밈마다 `<div style="display: inline;…">`를 겹칩니다.
- 색은 지금 팔레트(테마와 OSC 4 등으로 바꾼 값)의 `rgb(r, g, b)`로 씁니다.
- 하이퍼링크(OSC 8)는 주소가 `http://`·`https://`·`mailto:`·`file://`(대소문자 무시)로 시작할 때만 `<a href>`에 주소를 씁니다. 그 밖의 주소(앞에 공백·제어 문자가 붙은 것 포함)는 글과 `<a>` 태그를 남긴 채 `href="#"`로 씁니다(Ghostty main #15347과 같음).
- 주소의 비ASCII·공백·제어 바이트는 `%XX`로 인코딩하고 `<`·`>`·`&`·따옴표는 이스케이프합니다.
- 글은 `<`·`>`·`&`·따옴표를 이스케이프하고 ASCII 밖 글자는 숫자 참조(`&#9584;`)로 씁니다.

복사 설정과의 관계:

- `clipboard-codepoint-map`은 `plain`·`vt`·`html`·`mixed` 모두에 적용합니다(Ghostty와 같음). `vt`·`html`에서는 글자 칸의 글자(결합 글자 포함)만 바꾸고 꾸밈은 그대로이며, 바꾼 글도 `html`에서는 이스케이프·숫자 참조로 씁니다. 하이퍼링크 주소와 빈 칸에는 걸지 않습니다. `write_selection_file` 같은 파일 쓰기에는 적용하지 않습니다(Ghostty도 맵을 주지 않음).
- `clipboard-trim-trailing-spaces`는 글에는 줄 끝 공백을 지웁니다. 꾸밈 있는 `vt`·`html`에서는 Ghostty처럼 글자 없는 칸만 빼고 직접 친 공백은 남기며, `vt`에서는 끝의 빈 줄을 남길지만 정합니다.
- 앱 안 선택 클립보드(`copy-on-select`의 `primary`·`both`, ⌘⇧V)는 Ghostty와 달리 글만 담습니다. 붙여넣을 때 HTML을 읽지 않습니다.
- 확인한 것은 단위 시험까지이고, 실제 창에서 `osascript -e 'clipboard info'`로 형식을 본 확인은 아직 하지 않았습니다.

| 동작 | 하는 일 | macOS 기본 |
|---|---|---|
| `copy_to_clipboard` / `paste_from_clipboard` | 복사 / 붙여넣기. `copy_to_clipboard:<형식>`으로 복사 형식을 정합니다(아래). 형식을 안 주면 `mixed`. 기본 묶음은 `performable`이라 고른 글(복사)이나 클립보드 글(붙여넣기)이 없으면 키는 프로그램으로 갑니다(Ghostty와 같다) | `super+c` / `super+v` |
| `paste_from_selection` | 선택 클립보드 붙여넣기(`copy-on-select`의 `primary`·`both`로 담은 글, 붙여넣기 보호를 거침, 비었으면 아무것도 하지 않음. 시스템 클립보드와 다름) | `super+shift+v`(macOS) / `shift+insert`(그 밖) |
| `new_window` | 새 창(창이 하나도 없을 때도 열림. 마지막 창을 닫았을 때 앱이 끝나는지는 `quit-after-last-window-closed`) | `super+n` |
| `new_tab` / `close_surface` / `close_tab` | 새 탭 / 칸 닫기(칸이 하나면 탭) / 탭을 칸째 닫기 | `super+t` / `super+w` / `super+alt+w` |
| `goto_tab:N` / `last_tab` | N번째 / 마지막 탭 | `super+1`~`8` / `super+9` |
| `next_tab` / `previous_tab` | 다음 / 앞 탭 | `super+shift+]` `ctrl+tab` / `super+shift+[` `ctrl+shift+tab` |
| `new_split:right` `down` `left` `up` `auto` | 고른 칸을 나눠 그쪽에 새 칸(`auto`는 긴 쪽) | `super+d`(right) / `super+shift+d`(down) |
| `goto_split:previous` `next` `left` `right` `up` `down` | 앞·다음 칸, 그쪽에 붙은 칸으로(`top`·`bottom`도 받음) | `super+[` / `super+]` / `super+alt+방향키` |
| `resize_split:방향,포인트` | 고른 칸을 감싼 경계를 그쪽으로 민다 | `super+ctrl+방향키`(10) |
| `equalize_splits` | 같은 줄에 선 칸들을 같은 크기로 | `super+ctrl+equal` |
| (마우스) 칸 사이 경계선을 끌기 / 두 번 누르기 | 경계선 위(선 양쪽 3pt까지)에서 포인터가 크기 조절 모양이 되고, 왼쪽 단추로 끌면 그 경계선의 비율만 바뀝니다(양쪽 칸 최소 10pt, Ghostty와 같음). 누른 자리에서 10pt 넘게 움직여야 비율이 바뀝니다(Ghostty `DragGesture` 기본). 두 번 누르면 그 탭의 모든 칸을 고르게(`equalize_splits`와 같음). 누른 것은 프로그램(마우스 보고)·글 고르기에 가지 않고, 끄는 동안 다른 누름도 가지 않습니다. 칸 하나를 크게 보는 중에는 경계선이 없습니다. 칸 끌기 손잡이보다 경계선이 먼저 맞습니다. 격리한 실제 창에서 마우스(CGEvent)로 끌기·두 번 누르기를 확인했습니다. 두 번 누르기 간격은 `click-repeat-interval`을 따릅니다 | 마우스 |
| `toggle_split_zoom` | 고른 칸만 탭 전체로 크게 보기 / 되돌리기 | `super+shift+enter` |
| `undo` / `redo` | 닫은 칸·탭을 원래 자리에 되살리기(`undo-timeout` 안에서) / 되살린 것을 다시 닫기. 되살릴 것이 없으면 키는 프로그램으로 갑니다(Ghostty의 `performable`과 같다) | `super+z` `super+shift+t` / `super+shift+z`(macOS만) |
| `increase_font_size:N` / `decrease_font_size:N`(N은 유한한 수. 빼면 1) / `reset_font_size` | 고른 칸의 글자 크기(같은 창의 다른 칸과 다른 창은 그대로). `reset_font_size`는 `font-size`로 | `super+=` / `super+-` / `super+0` |
| `scroll_page_up` / `scroll_page_down` | 스크롤백 한 쪽 | `shift+page_up` `super+page_up` / 아래도 같음 |
| `jump_to_prompt:-1` / `jump_to_prompt:1` | 앞·뒤 프롬프트로(셸 통합). 값은 -32768~32767 정수이고 틀리면 설정 경고입니다(빼면 -1) | `super+arrow_up` `super+shift+arrow_up` / `super+arrow_down` `super+shift+arrow_down` |
| `scroll_to_top` / `scroll_to_bottom` | 맨 위 / 맨 아래 | `shift+home` `super+home` / `shift+end` `super+end` |
| `scroll_page_lines:N` / `scroll_page_fractional:F` | N줄 / 화면의 F배만큼 스크롤(양수면 아래로, 음수면 위로) | (없음) |
| `toggle_fullscreen` | 전체 화면 켜고 끄기 | `super+ctrl+f` `super+enter`(macOS) |
| `toggle_maximize` | 지금 창 최대화 켜고 끄기(Ghostty와 같이 기본 키 없음) | (없음) |
| `toggle_window_float_on_top` | 지금 창을 다른 창 위에 항상 띄우기 켜고 끄기(Ghostty는 macOS만 구현). 윈도우 메뉴의 "항상 위에 띄우기"(체크 표시, 앞에 있는 창의 상태를 따름)와 같은 동작입니다 | (없음) |
| `close_window` / `close_all_windows` | 지금 창 / 모든 창 닫기. 프로그램이 도는 칸이 있으면 `confirm-close-surface`에 따라 확인 막대로 묻습니다(`close_all_windows`는 Ghostty 문서가 "효과 없음, `all:close_window`를 쓰라"고 한 동작인데 Kkaebi는 닫습니다) | `super+shift+w` / `super+shift+alt+w`(macOS) |
| `goto_window:previous` / `goto_window:next` | 창을 만든 차례대로 앞·뒤 창에 포커스(끝에서 돌아감, 퀵 터미널은 건너뜀) | (없음) |
| `move_tab:N` | 지금 탭을 N칸 옮김(양수는 오른쪽, 음수는 왼쪽, 끝을 넘으면 돌아감) | (없음) |
| `move_tab_to_new_window` | 지금 탭을 새 창으로 떼어 냄. 탭이 하나뿐이면 아무것도 하지 않습니다 | (없음) |
| `reset_window_size` | 창을 새 창이 만들어질 크기(`window-width`·`window-height`, 없으면 기본)로 되돌림. 전체 화면에서는 하지 않고, 최대화는 풀고 되돌립니다 | (없음) |
| `toggle_window_decorations` | 지금 창의 제목 막대·테두리 켜고 끄기(Ghostty는 Linux만 구현). 설정을 다시 읽으면 `window-decoration`으로 돌아갑니다 | (없음) |
| `toggle_visibility` | 모든 창 숨기기 / 다시 보이기(macOS만). Ghostty처럼 Kkaebi가 맨 앞 앱이면 숨기고(보고 있는 칸이 전체 화면이면 아무것도 하지 않습니다), 아니면 숨긴 창을 되살려 맨 앞으로 가져옵니다. 다른 앱 뒤에 보이는 창도 숨기지 않고 앞으로 가져옵니다 | (없음, 전역 단축키 `global:`와 함께 쓰는 동작) |
| `start_search` / `end_search` | 찾기 막대 열기 / 닫기. 막대에서 글을 치면 바로 맞은 곳을 모두 칠하고 `-/N`을 보입니다(아무것도 고르지 않고 화면도 옮기지 않음). Enter(위 단추)를 처음 누르면 맨 아래, Shift-Enter(아래 단추)를 처음 누르면 맨 위 맞은 곳을 고르고, 이어서 위로·아래로 돕니다. Esc로 닫습니다. ASCII는 대문자를 쳐도 대소문자를 무시하고(`É`와 `é` 같은 비ASCII는 가림) 줄 끝 빈칸은 깎습니다. 고른 곳은 출력이 와도 같은 내용을 따라갑니다. 기본 묶음은 `performable`이라 막대가 닫혀 있으면 Esc는 프로그램으로 갑니다 | `super+f` / `escape` `super+shift+f`(macOS) |
| `navigate_search:next` / `navigate_search:previous` | 위(오래된 쪽) / 아래 맞은 곳으로 | `super+g` / `super+shift+g` |
| `toggle_command_palette` | 명령 팔레트 열기·닫기 | `super+shift+p` |
| `clear_screen` | 화면 지우기(Ghostty 1.4.0의 `clear_screen`). 대체 화면이면 아무것도 하지 않고 키를 프로그램에 넘깁니다(기본 묶음의 `performable`). 아니면 스크롤백과 고른 글을 지웁니다. 커서가 프롬프트가 아니면(셸 통합이 없으면 늘 이쪽입니다) 커서 윗줄까지만 지우고 남은 줄을 맨 위로 올리며 kitty 그림을 지우고, PTY에는 아무것도 보내지 않습니다. 커서가 프롬프트이면(OSC 133으로 커서 줄에 프롬프트 표시가 있거나 커서 칸이 프롬프트·입력) 화면을 지우고 PTY에 FF(Ctrl-L)를 보내 셸이 다시 그리게 합니다. 읽기 전용 칸은 지우되 FF는 보내지 않습니다 | `super+k` |
| `clear_scrollback` | 스크롤백만 지웁니다(kitty `clear_terminal scrollback`. Ghostty에는 없는 동작). 보이는 화면·커서·셸은 그대로이고 PTY에는 아무것도 보내지 않습니다. 고른 글과 스크롤백에 걸친 kitty 그림은 지웁니다. 대체 화면이면 아무것도 하지 않고 키를 프로그램에 넘깁니다 | (없음) |
| `clear_last_command` | 지금 프롬프트 바로 위 명령 하나(프롬프트·입력·출력 전부)를 지우고 아래 줄을 끌어올립니다(kitty `clear_terminal last_command`). 셸 통합(OSC 133)이 줄마다 알리는 프롬프트 표시가 있어야 하고, 없거나 위에 명령이 없으면 아무것도 하지 않습니다. 이어서 누르면 한 명령씩 더 지웁니다. 스크롤백 안의 줄도 지웁니다. 셸에는 아무것도 보내지 않아 프롬프트는 그대로 남습니다. 지우면 주 화면에 놓인 kitty 그림은 줄을 따라가지 못해 모두 지웁니다. 대체 화면이면 아무것도 하지 않고 키를 프로그램에 넘깁니다 | (없음) |
| `select_all` | 스크롤백까지 모두 고르기. 글이 있는 첫 칸부터 마지막 칸까지이고 앞뒤의 빈 줄·빈칸·탭은 뺍니다(Ghostty `Screen.selectAll`). 글이 하나도 없으면 아무것도 바꾸지 않습니다. 고른 글을 `copy-on-select`로 복사하지는 않습니다(Ghostty는 복사합니다, 아직 같지 않음) | `super+a` |
| `reload_config` | 설정 다시 읽기 | `super+shift+comma` |
| `quit` | 앱 끝내기(프로그램이 도는 칸이 있으면 묻습니다) | `super+q` |
| `prompt_surface_title` / `set_surface_title:글` | 지금 칸의 제목을 입력 막대로 묻기 / 정하기. 사람이 붙인 제목은 프로그램이 정한 제목보다 먼저 보이고, 빈 글이면 지워져 프로그램 제목으로 돌아갑니다 | (없음, 메뉴 "셸 › 제목 바꾸기…"와 팔레트) |
| `prompt_tab_title` / `set_tab_title:글` | 지금 탭의 제목을 입력 막대로 묻기 / 정하기. 탭 제목은 그 탭 칸들의 제목보다 먼저 보이고, 빈 글이면 지워져 칸 제목으로 돌아갑니다. 닫았다 `undo`하면 따라 돌아옵니다 | (없음, 메뉴 "셸 › 탭 제목 바꾸기…"와 팔레트) |
| `new_tab_group` / `leave_tab_group` / `join_tab_group` | 탭 묶음(#933): 지금 탭을 새 묶음에 혼자 넣기(색은 번호마다 돌아가며 정해지고 이름은 없음 `묶음`) / 묶음에서 빼기(묶음 가운데 탭이면 묶음 바로 뒤로 나가고, 가장자리 탭이면 제자리에서 묶음만 벗음) / 옆 탭의 묶음에 넣기(왼쪽 탭의 묶음이 먼저, 없으면 오른쪽. 이웃이 같은 묶음이거나 묶음이 없으면 아무 일도 없음). 이미 혼자뿐인 묶음의 탭에는 `new_tab_group`이 아무 일도 하지 않습니다. iTerm2 3.7·Warp의 탭 그룹 모양이고 Ghostty·kitty에는 없습니다 | (없음, 탭 오른쪽 단추 메뉴와 팔레트) |
| `toggle_tab_group` / `prompt_tab_group_title` / `set_tab_group_title:글` / `set_tab_group_color:색` / `dissolve_tab_group` | 지금 탭이 든 묶음에 하는 일(묶음에 들지 않았으면 아무 일도 없음): 접기·펴기 / 이름을 입력 막대로 묻기(탭 제목 바꾸기와 같은 막대) / 이름 정하기(빈 글이면 기본 이름으로, 제어 문자를 지우고 60자로 자름) / 색 정하기(`none` `blue` `purple` `pink` `red` `orange` `yellow` `green` `teal` `graphite`, 탭 색과 같은 목록) / 묶음 풀기(탭은 그대로 남고 묶음만 없어짐). 접은 묶음은 머리표만 보이되 지금 고른 탭은 보입니다(Warp·브라우저 탭 그룹처럼 접어도 지금 보는 탭을 숨기지 않습니다) | (없음, 머리표를 누르거나 오른쪽 단추 메뉴와 팔레트) |
| `prompt_window_title` / `set_window_title:글` | 지금 창의 제목을 입력 막대로 묻기 / 정하기. 설정 `title`이 있으면 그것이 먼저이고, 아니면 이 제목, 없으면 지금 탭 제목입니다. 빈 글이면 지웁니다. 탭 줄에는 영향이 없습니다 | (없음, 메뉴 "셸 › 창 제목 바꾸기…"와 팔레트) |
| `save_as_session[:경로]` / `goto_session:경로` | kitty처럼 지금 창·탭·칸 배치를 세션 파일로 쓰기 / 세션 파일을 열어 그 배치를 더하기(아래 "kitty 세션 파일" 절의 "쓰기와 불러오기"). `save_as_session`은 경로가 없으면 입력 막대로 묻습니다. `goto_session`은 경로가 꼭 있어야 하고 고르는 화면은 없습니다. 키 묶음·메뉴·팔레트에서만 부르고 제어 소켓·AppleScript·OSC로는 부르지 않습니다 | (없음, `save_as_session`은 메뉴 "셸 › 세션 파일로 저장…"과 팔레트) |
| `copy_title_to_clipboard` | 지금 칸의 터미널 제목(사람이 붙인 것, 없으면 프로그램이 정한 것)을 클립보드로 복사합니다. 제목이 없거나 비면 하지 않습니다 | (없음, 팔레트) |
| `write_scrollback_file:할일[,형식]` / `write_screen_file:할일[,형식]` / `write_selection_file:할일[,형식]` | 스크롤백 전체 / 화면 / 고른 글을 파일로 쓰고(형식은 `plain`(기본, 글만)·`vt`(색·꾸밈 이스케이프가 든 글, `.txt`)·`html`(바탕·글자 기본색을 넣은 HTML, `.html`)이고 쉼표 앞뒤에 공백을 두지 않습니다. 형식이 틀리면 설정 경고입니다), 할일이 `copy`면 경로를 클립보드에, `paste`면 칸에 붙여넣고, `open`이면 기본 앱으로 엽니다. 파일은 이 사용자 전용 임시 폴더에 두고 앱이 끝날 때 지웁니다. 고른 글이 없으면 아무것도 하지 않습니다. `plain`은 Ghostty처럼 화면 폭에서 접힌 줄을 잇고, 끝의 빈 줄은 내지 않으며, 직접 친 줄 끝 공백은 남깁니다 | `write_screen_file`: `super+shift+j`(paste) `super+shift+alt+j`(open) `super+ctrl+shift+j`(copy)(macOS). 나머지는 (없음, 팔레트에 열기·복사) |
| `adjust_selection:방향` | 고른 것의 끝점을 옮깁니다. 방향은 `left` `right`(글이 있는 앞·다음 칸까지 빈 칸을 건너뛰고 줄을 넘어감) `up`(맨 윗줄이면 줄 처음으로) `down`(글이 있는 다음 줄로, 없으면 줄 끝으로) `page_up` `page_down`(한 화면만큼 옮길 수 없으면 `home`·`end`) `home` `end`(글이 있는 마지막 줄의 끝) `beginning_of_line` `end_of_line`. Ghostty `Selection.adjust`와 같습니다. 고른 것이 없으면 아무것도 하지 않습니다 | `shift+arrow_left` `right` `up` `down`(`performable`이라 고른 것이 없으면 키는 프로그램으로 갑니다). Ghostty는 `shift+home` `end` `page_up` `page_down`도 이 동작이지만 Kkaebi는 그 키를 스크롤에 둡니다 |
| `input_unicode_character` | 유니코드 글자 찾기 목록을 엽니다(kitty `unicode_input` kitten, Ghostty에는 없는 동작. 편집 메뉴 "유니코드 글자 넣기…", 명령 팔레트). 글자를 치면 목록이 바뀝니다: 16진 코드(`2192`·`U+2192`·`0x2192`, 하나만)로 읽히면 그 글자가 맨 앞에 오고, 이어서 **이름 낱말**(`right arrow`처럼 낱말마다 이름 낱말의 앞부분이어야 하고 모두 맞아야 함, 대소문자 무시)에 맞는 글자가 이름이 짧은 차례로 100개까지 나옵니다. 아무것도 안 치면 자주 쓰는 글자(화살표·수학·따옴표·상자 그리기)가 보입니다. 위·아래로 고르고 Enter를 누르면 **사람이 친 글(IME 확정 글)과 같은 길**로 글자 하나가 고른 칸에 갑니다(붙여넣기가 아니라 괄호 붙여넣기 틀·붙여넣기 확인이 붙지 않고, 읽기 전용 칸·vi 복사 모드에서는 목록을 열지 않으며, 같은 묶음 칸에는 그대로 갑니다). 넣을 수 없는 글자는 목록에 없습니다: 공백·제어 문자(C0·DEL·C1)·서로게이트·비문자(U+FDD0~FDEF, U+xxFFFE·xxFFFF)·U+10FFFF 밖(kitty는 비문자를 막지 않고 U+0020 이하를 막습니다). 방향 제어 글자(U+202E 등)는 넣을 수 있지만 목록에는 `□`로 그리고 코드 포인트·이름만 보입니다. 이름 검색은 CJK 한자·한글 음절 같은 규칙 이름 글자(수만 개)를 뺍니다. 코드로 넣으세요. kitty의 탭(코드·이름·이모지·즐겨찾기), 최근 글자(`.` 번호), 즐겨찾기 파일, 이모지 모양 고르기(`unicode_input_emoji_variation`)는 하지 않습니다. 이름 표는 크레이트 `unicode_names2`(Unicode 17.0 이름, 목록을 열 때 만드는 검색 표가 메모리를 약 2MB 씁니다. 디버그 빌드에서 잰 값이고 릴리스는 재지 않았습니다). AppleScript `perform action`에서는 열지 않습니다 | `ctrl+shift+u`(macOS, kitty의 `kitty_mod+u`) / 없음(그 밖. GTK 입력기의 유니코드 입력 키와 겹칠 수 있음) |
| `activate_copy_mode` | vi 복사 모드에 들어갑니다(아래 "vi 복사 모드"). 키 테이블 `copy_mode`를 켜고, 이 칸에서는 키·IME 확정 글·붙여넣기가 프로그램에 가지 않습니다. 찾기 막대·팔레트·제목 입력이 열려 있으면 들어가지 않고, `keybind = clear`로 `copy_mode` 테이블을 지웠으면 안내만 합니다 | `ctrl+shift+x` |
| `copy_mode:이름` | 복사 모드 안의 동작(기본은 `copy_mode` 키 테이블에 묶여 있고 모드 밖에서는 아무 일도 하지 않습니다). 이름: `left` `right` `up` `down` `line_start` `line_end` `top` `bottom` `half_page_up` `half_page_down` `page_up` `page_down` `select` `select_line` `select_block` `word_forward` `word_backward` `word_end` `line_content_start` `viewport_top` `viewport_middle` `viewport_bottom` `next_line` `other_end` `other_end_horiz` `search_forward` `search_backward` `search_next` `search_prev` `jump_forward` `jump_backward` `jump_till_forward` `jump_till_backward` `jump_again` `jump_reverse` `copy` `exit` | (복사 모드 안) |
| `copy_url_to_clipboard` | 마우스 아래 링크(화면의 URL·OSC 8) 주소를 클립보드에 | (없음) |
| `hints:종류[,동작]` | 화면에 보이는 칸에서 `종류`에 맞는 곳마다 라벨(`1`~`9`·`a`~`z`, 35개를 넘으면 `00`부터 두 글자, 맨 아래가 `1`)을 붙이고 키로 고릅니다(kitty `hints` kitten, Ghostty에는 없는 동작). 종류: `url`(스킴 주소)·`path`(경로·파일 이름, 끝의 `:줄:칸`은 뗌)·`linenum`(`경로:줄`)·`line`(줄 전체)·`hash`(16진 7~128자)·`word`(낱말, 세 글자 이상)·`hyperlink`(OSC 8 링크)·`regex`(설정 `hint-regex`에 맞는 글, 위 표)·`ip`(IPv4·IPv6 주소, 모양이 맞고 주소로 읽히는 것만). 동작: `open`(`url`·`path`·`linenum`·`hyperlink`만, 안 적으면 이것)·`copy`(시스템 클립보드, `regex`·`ip`는 안 적으면 이것이고 `open`은 받지 않음)·`paste`(그 칸에 붙여넣기, `line`·`hash`·`word`는 안 적으면 이것). 쉼표 앞뒤에 공백을 두지 않습니다. 틀린 값은 설정 경고입니다. 라벨 글자를 치면 후보가 하나 남을 때 바로 고르고, 후보가 여럿이면 더 치거나 Enter·Space로 친 라벨을 확정합니다. Backspace는 지우고 Esc는 그만둡니다. 라벨에 없는 글자는 받지 않습니다. 키는 PTY로 가지 않고(⌘·Ctrl 조합은 힌트를 닫고 키 묶음으로 갑니다) 영문 자판으로 칩니다. `open`은 ⌘클릭과 같은 길이라 확인 막대·허용 목록을 그대로 지나고 열 수 있는 것에만 라벨이 붙습니다. `paste`는 사람의 붙여넣기와 같아 괄호 붙여넣기 틀·위험 제어 바이트 바꾸기·붙여넣기 보호를 지나고 읽기 전용 칸에는 붙여넣지 않습니다. `linenum`은 `open`·`paste` 모두 편집기 명령 `$EDITOR +줄 '경로'`를 붙여넣고 Enter는 보내지 않습니다(`copy`는 그 명령을 복사). 화면 글이 바뀌면(출력·스크롤) 힌트를 닫고, 스크롤백은 찾지 않습니다(ADR-094) | macOS: `ctrl+shift+e`=`hints:url`, `ctrl+shift+p>f`=`hints:path,paste`, `ctrl+shift+p>shift+f`=`hints:path,open`, `ctrl+shift+p>l`=`hints:line,paste`, `ctrl+shift+p>w`=`hints:word,paste`, `ctrl+shift+p>h`=`hints:hash,paste`, `ctrl+shift+p>n`=`hints:linenum,open`, `ctrl+shift+p>y`=`hints:hyperlink,open`(kitty 기본 묶음과 같은 키, Ghostty 1.4.0 macOS 기본에는 없음). 다른 OS는 없음(Ghostty Linux 기본 `ctrl+shift+e`와 겹침) |
| `toggle_panel` | 화면 가장자리에 고정되는 패널 창(kitty `panel`)을 `panel-*` 설정대로 열고, 열려 있으면 보이고 숨깁니다(숨겨도 칸의 프로그램은 계속 돕니다). 포커스를 잃어도 숨지 않습니다. 사용자가 쓴 키 묶음(`global:`도 됨)·메뉴에서만 부르고 AppleScript `perform action`에는 열지 않습니다. 창 상태 복원과 `save_as_session`에서 빠집니다. 아래 "화면 가장자리 패널" 절 | (없음) |
| `toggle_quick_terminal` | 퀵 터미널(화면 가장자리에서 미끄러져 나오는 창) 보이기·숨기기. 자리·크기·화면·움직임은 `quick-terminal-*` 설정. 창 상태 복원에서 빠집니다 | (없음, `global:`로 묶으세요) |
| `toggle_background_opacity` | 지금 창의 바탕 투명도를 `background-opacity`와 불투명 사이에서 바꿉니다. `background-opacity`가 1 이상이면 아무것도 하지 않습니다(창이 처음부터 불투명하게 만들어집니다). 창마다 따로이고 설정을 다시 읽어도 남습니다. 창 자체를 불투명으로 바꾸는 것이 아니라 바탕을 칠하는 알파만 바꿉니다 | (없음) |
| `toggle_mouse_reporting` | 지금 칸의 마우스 보고(프로그램에 마우스 보내기)를 끄고 켭니다. 끄면 프로그램이 요청해도 보내지 않아 마우스로 늘 고르기를 할 수 있습니다. 처음 값은 `mouse-reporting`이고, 이 동작으로 정한 값은 그 칸에서 다시 바꿀 때까지 설정을 다시 읽어도 남습니다 | (없음) |
| `toggle_secure_input` | 초점 칸의 칸 단위 보안 입력을 켜고 끕니다(그 칸이 초점일 때만 보안 입력이 켜짐). `macos-auto-secure-input = false`면 아무 일도 없습니다. 앱 전체를 켜고 끄는 메뉴 `보안 키보드 입력`과 다릅니다 | (없음) |
| `toggle_readonly` | 지금 칸을 읽기 전용으로 하거나 풉니다. 읽기 전용 칸에는 키·IME 확정 글자·붙여넣기·마우스 보고·초점 보고·`text:`/`csi:`/`esc:`(`all:` 포함)·`btctl send`·`btctl run`이 모두 가지 않습니다(ADR-018). 고르기·복사·스크롤·키 묶음 동작은 그대로 되고, 칸을 닫거나 끝낼 때는 프로그램이 돌지 않아도 늘 묻습니다. 탭 제목 앞에 🔒가 붙습니다. 프로그램이 물은 것에 터미널이 답하는 바이트(커서 위치·색 질의 등)는 막지 않습니다 | (없음) |
| `toggle_broadcast_group:N` | 지금 칸을 N번(0~15) 입력 함께 보내기 묶음에 넣거나 뺍니다. 이미 그 묶음이면 빠지고, 다른 묶음이면 옮깁니다. 같은 묶음의 칸끼리는 사람이 친 키·IME 확정 글자·붙여넣기·`text:`/`csi:`/`esc:` 묶음이 서로 갑니다. 키는 받는 칸마다 그 칸의 모드(커서 키 모드·kitty 키보드 프로토콜·modifyOtherKeys)로 다시 인코딩하고, 붙여넣기는 칸마다 그 칸의 괄호 붙여넣기 모드로 따로 감쌉니다(위험 바이트는 공백). 붙여넣기 보호는 받는 칸 가운데 한 칸이라도 줄바꿈이 바로 실행되면 묻습니다. 읽기 전용 칸·끝난 칸은 받지 않고, 읽기 전용이거나 암호 입력 중인 칸에서 친 글은 퍼지지 않습니다. 조합 중인 글, 마우스, 초점 보고, `btctl send`·`btctl run`은 가지 않습니다. 묶음에 든 칸은 묶음 색 테두리(2pt)로 보이고, 창이 여럿이어도 같은 묶음이면 이어집니다. 기본 키는 없습니다(Ghostty 열린 PR #13745는 기본 키를 두지만 아직 병합되지 않았습니다). 명령 팔레트에 묶음 0·1·2 항목이 있습니다 | (없음) |
| `clear_broadcast_groups` | 모든 칸을 입력 함께 보내기 묶음에서 뺍니다 | (없음) |
| `set_window_theme:config` `system` `light` `dark` | 이번 실행 동안의 창 테마. 설정 파일은 바꾸지 않고, 설정을 다시 읽어도 남으며, `config`면 설정의 `window-theme`으로 돌아갑니다. 모든 창에 적용됩니다. `window-theme = auto`처럼 바탕색을 따르는 일은 `config`일 때만 합니다 | (없음) |
| `open_config` | 설정 파일(`~/.config/kkaebi/config`)을 기본 텍스트 편집기로 엽니다(macOS `open -t`, 셸을 거치지 않고 인자 배열로). 파일이 없으면 주석만 든 견본을 만들어 엽니다. `open_config:os_open`이 기본이고 `new_window`(Ghostty에서는 GTK 전용)는 받아서 같은 일을 합니다. 팔레트·메뉴의 "설정 파일 열기"와 같습니다 | `super+comma`(macOS) |
| `text:글` / `csi:…` / `esc:…` | 글·이스케이프 보내기 | |
| `cursor_key` | Ghostty처럼 설정에 쓸 수 없습니다(Ghostty 안에서만 쓰는 동작). 쓰면 경고하고 묶지 않습니다 |
| `reset` | 터미널 초기화(VT의 RIS와 같다): 화면·스크롤백·모드·고른 것을 비웁니다. 칸의 프로그램에는 아무것도 보내지 않으므로 셸은 Enter를 눌러야 새 프롬프트를 그립니다 | (없음) |
| `scroll_to_row:N` | 스크롤백 맨 위를 0으로 센 N번째 줄이 화면 맨 위에 오게 스크롤. 범위를 넘으면 맨 아래 | (없음) |
| `scroll_to_selection` | 고른 곳이 보이게 스크롤(시작 줄이 이미 보이면 그대로, 아니면 그 줄이 맨 위로). 고른 것이 없으면 아무것도 하지 않습니다 | `super+j`(macOS, `performable`) |
| `toggle_marker:<종류> <색 번호> <글>...` | kitty `toggle_marker`(`docs/marks.rst`). 이 칸의 보이는 글에서 맞는 곳을 마커 색으로 칠합니다(격자는 바꾸지 않는 덧칠). 종류는 `text`(글 그대로)·`itext`(대소문자 무시)·`regex`·`iregex`이고 `function`(파이썬 함수 마커)은 없습니다. 색 번호는 1~3(그 밖은 1~3으로 맞춤)이고 `<색 번호> <글>` 짝을 여러 개 쓸 수 있습니다(같은 자리에서는 앞 짝이 이김). 낱말은 kitty처럼 따옴표와 백슬래시로 나눕니다: 정규식의 `\b`는 설정에 `\\b`로 씁니다(예 `f1=toggle_marker:iregex 1 \\bERROR\\b 2 \\bWARNING\\b`). 칸마다 마커는 하나이고, 같은 명세를 다시 걸면 끄고 다른 명세는 바꿉니다. 한 줄(화면의 줄 하나, 접힌 줄도 줄마다) 안에서만 맞춥니다. 정규식 상한은 `link-url-regex`와 같습니다. 정규식을 못 읽으면 막대 알림으로 알립니다. kitty와 다른 점: 같은 명세인지 볼 때 대소문자 구분(`text`와 `itext`)도 따집니다 | (없음) |
| `remove_marker` | 이 칸의 마커를 지웁니다(없으면 아무 일도 없음) | (없음) |
| `scroll_to_mark:[prev\|next] [색 번호]` | kitty `scroll_to_mark`. `prev`(기본)는 보이는 맨 윗줄 위의 가장 가까운 마크 줄이 맨 윗줄에, `next`는 보이는 맨 아랫줄 아래의 가장 가까운 마크 줄이 맨 아랫줄에 오게 스크롤합니다. 색 번호(0~3, 0·생략은 아무 마크)로 한 가지 마크만 찾습니다(`scroll_to_mark:prev 1`, `scroll_to_mark:2`). 마커가 없거나 대체 화면(vim·less)이면 아무 일도 하지 않고, 스크롤백은 위로 5만 줄까지만 훑습니다 | (없음) |
| `search:글` / `search_selection` | 그 글로 / 고른 글로 찾기를 시작하고 찾기 막대에 보입니다. 이미 찾는 중이면 글을 바꿉니다. `search:`처럼 글이 비면 찾기만 취소하고 막대는 닫지 않습니다. 글은 이스케이프를 풀지 않고, 첫 줄·256자까지 씁니다. `search_selection`은 고른 것이 없으면 아무것도 하지 않습니다 | `search_selection`: `super+e`(macOS, `performable`) |
| `set_font_size:N` | 고른 칸의 글자 크기를 N pt로(`increase_font_size`와 같이 6~72로 제한) | (없음) |
| `unbind` | 그 트리거 지우기 | |

### 받기만 하는 키 묶음 동작

Ghostty 설정에 흔한 아래 동작은 `keybind`에 써도 경고가 나지 않습니다. 동작이 있는 묶음이라 키를 먹고(프로그램에 보내지 않음, Ghostty와 같음) 하는 일은 없습니다. `inspector`와 `crash`는 Ghostty처럼 인자가 꼭 있어야 하고, 틀린 인자는 오류입니다.

| 동작 | 왜 받기만 하는가 |
|---|---|
| `check_for_updates` | Kkaebi에는 자동 업데이트가 없습니다(릴리스는 직접 받습니다). 만들지 않습니다 |
| `inspector:toggle` `show` `hide` | 터미널 검사기가 없습니다. 만들지 않습니다 |
| `show_gtk_inspector` | GTK 전용입니다(Ghostty도 macOS에서는 아무 일도 하지 않음) |
| `show_on_screen_keyboard` | 화상 키보드는 GTK·Windows 쪽 기능입니다 |
| `toggle_tab_overview` | 네이티브 탭이 없어(탭은 앱이 직접 그림) 모아 보는 화면이 없습니다 |
| `crash:main` `io` `render` | 일부러 앱을 죽여 충돌 처리를 시험하는 디버그 동작입니다. 데이터를 잃을 수 있어 하지 않습니다 |

설정 다시 읽기는 글꼴·색(이미 열린 탭 포함)·키 묶음(전역 단축키 포함)·여백·Option 키를 바꿉니다. 바깥에서 부르려면 `btctl reload-config`. 퀵 터미널은 `btctl quick`.

## vi 복사 모드

키보드만으로 스크롤백을 돌아다니며 글을 고르고 복사합니다(WezTerm CopyMode·Alacritty vi mode·iTerm2 copy mode처럼. Ghostty·kitty에는 없습니다, ADR-103). `ctrl+shift+x`로 들어가고, 모드는 칸 하나에 속합니다(다른 칸을 고르면 그 칸의 모드는 끝납니다).

기본 키는 `copy_mode`라는 키 테이블입니다(위 "키 테이블"과 같은 문법). WezTerm의 기본 묶음을 따랐고 Alacritty vi mode와 같은 키가 많습니다. 모드 밖의 기본 묶음과는 겹치지 않습니다(들어가는 키 `ctrl+shift+x`는 Ghostty 기본에도 kitty 기본 묶음에도 없습니다. 모드 안의 키는 테이블이 켜진 동안만 듣습니다).

| 키 | 하는 일 |
|---|---|
| `h` `j` `k` `l`, 방향키 | 한 칸 왼쪽·아래·위·오른쪽. 줄 끝·스크롤백 끝에서 멈춥니다(다음 줄로 넘어가지 않음) |
| `0` / `home`, `$` / `end` | 줄 맨 앞 칸 / 줄의 글자 끝(`$` 뒤에 위아래로 움직이면 줄마다 글자 끝) |
| `g` / `G` | 스크롤백 맨 위 / 맨 아래 줄 |
| `w` `b` `e`, `tab` `shift+tab`, `alt+f` `alt+b`, `alt+→` `alt+←` | 다음 낱말 처음 / 앞 낱말 처음 / 낱말 끝. 낱말 경계는 아래 설명 |
| `^`, `alt+m` | 줄의 첫 비공백 칸(공백뿐인 줄은 맨 앞 칸) |
| `H` `M` `L` | 지금 보이는 화면의 맨 위·가운데·맨 아래 줄(화면은 움직이지 않고, 칸은 바라는 칸을 지킴) |
| `ctrl+u` `ctrl+d` | 반 화면 위·아래 |
| `ctrl+b` `ctrl+f`, `page_up` `page_down` | 한 화면 위·아래 |
| `/` / `?` | 찾기 막대를 열어 앞으로(`/`)·뒤로(`?`) 찾을 글을 칩니다. `Enter`로 커서를 가장 가까운 맞은 곳 처음으로 옮기고 막대를 닫습니다(맞은 곳 강조는 남음). `Esc`는 막대만 닫고 모드에 남습니다. 빈 채로 `Enter`면 마지막으로 찾은 글 |
| `n` / `N` | 마지막으로 찾은 글을 같은 방향 / 반대 방향으로 다시 찾아 커서를 옮깁니다(끝에서 돔) |
| `f` `F` `t` `T` + 글자 | 같은 줄 안에서 그 글자를 오른쪽(`f` `t`)·왼쪽(`F` `T`)으로 찾아 그 자리(`f` `F`)나 바로 앞·뒤(`t` `T`)로 갑니다. 줄 밖은 찾지 않습니다 |
| `;` / `,` | 마지막 `f F t T`를 같은 방향 / 반대 방향으로 되풀이합니다 |
| `o` / `O` | 고르는 중이면 커서와 시작점을 바꿉니다 / 칸만 바꿉니다(줄은 그대로). 고르기가 없으면 아무 일도 없습니다 |
| `enter` | 다음 줄 맨 앞 칸(맨 아래 줄이면 그대로) |
| `v` / `V` / `ctrl+v` | 글자 / 줄 / 사각 고르기를 시작합니다(같은 키를 다시 누르면 끄고, 다른 종류 키를 누르면 시작점은 두고 종류만 바꿉니다). 고르기 끝은 커서입니다 |
| `y`, `super+c`(macOS)·`ctrl+shift+c` | 고른 글을 복사하고(`copy_to_clipboard` 기본 형식 `mixed`) 나갑니다. 고르기를 시작하지 않았으면 복사 없이 나갑니다 |
| `esc` `q` `ctrl+c` `ctrl+g` | 복사 없이 나갑니다 |

- 바꾸기: `keybind = copy_mode/h=copy_mode:right`, 지우기: `copy_mode/q=unbind`, 들어가는 키: `keybind = ctrl+shift+x=unbind` 후 다른 키에 `activate_copy_mode`. 다른 키에서 `copy_mode:exit` 등을 바로 부를 수도 있습니다(모드 밖에서는 아무 일도 하지 않습니다).
- 모드 중에는 묶이지 않은 키가 `catch_all=ignore`로 먹힙니다. 그래서 `super+t` 같은 일반 단축키도 모드를 나가기 전에는 듣지 않습니다(`copy_mode/super+t=new_tab`처럼 테이블에 따로 묶으면 됩니다). 키 순서(`>`)와 `performable:` 같은 접두사도 테이블 안에서 그대로 씁니다.
- 입력기: 모드 중에는 입력기를 꺼서 한글 입력 소스에서도 글자 키가 `ㅗ`·`ㅓ`가 아니라 같은 자리의 라틴 글자(`h`·`j`)로 맞습니다(macOS의 ⌘ 층 글자). IME 확정 글과 붙여넣기도 프로그램에 가지 않습니다. 들어갈 때 조합 중이던 글자는 먼저 칸에 확정합니다.
- 화면: 커서가 화면 밖으로 나가면 넘은 만큼만 스크롤합니다. 나가면(`y`·`esc`·`q`) 스크롤 자리가 들어가기 전으로 돌아갑니다(WezTerm은 나갈 때 맨 아래로 갑니다). 모드를 나가면 고른 것도 지워집니다. 모드 중인 칸의 탭 제목 앞에는 `[복사 모드]`가 붙습니다.
- 커서: 복사 모드 커서는 칸의 원래 커서(셸 커서) 대신 따로 그리는 블록입니다. 색은 `cursor-color`·`cursor-text`·`cursor-opacity`를 따르고(셀 색 설정 포함), 깜빡이지 않으며, 넓은 글자 위에서는 두 칸입니다. 평소 커서와 같은 그리기 길이라 CPU·GPU가 같은 픽셀을 냅니다. 고르기를 시작하지 않았을 때 고른 칸은 없습니다. 커서 줄이 화면 밖으로 스크롤돼 있으면(마우스 휠로 움직였을 때) 그리지 않습니다.
- 낱말(`w b e`):
  - 글자를 공백(공백·탭·빈 칸), `selection-word-chars`에 든 글자, 그 밖의 글자 세 종류로 나눠, 종류가 바뀌는 곳이 경계입니다.
  - 경계 글자가 이어진 덩어리(`::`, `),`)도 낱말 하나로 셉니다(vim의 `w`처럼).
  - 줄 바꿈은 공백이라 낱말이 줄을 넘지 않고, 빈 줄은 건너뜁니다. 글자 폭 때문에 자동으로 접힌 줄은 이어진 한 줄로 봅니다.
  - 넓은 글자는 글자 단위로 건너뜁니다.
  - 더 갈 낱말이 없으면 그 자리에 그대로 있습니다(vim은 끝 글자로 갑니다).
  - WezTerm 문서는 낱말의 정의를 적지 않았고 소스로 확인하지 못했으므로 이 규칙은 vim과 `selection-word-chars`에서 가져온 Kkaebi의 정함입니다.
- 넓은 글자(한글·CJK·이모지)는 두 칸이고 커서는 늘 앞 칸에 섭니다(오른쪽 반에 서지 않음). 위아래로 움직일 때는 바라는 칸을 기억해 짧은 줄을 지나도 돌아옵니다. 줄바꿈으로 이어진 줄은 `j`·`k`로는 화면 줄 단위로 움직이고, 복사하면 이어 붙고(줄 바꿈 없음), `V`는 이어진 줄 전체를 고릅니다.
- 출력이 계속 오는 동안:
  - 커서와 고르기 시작점은 줄의 안정된 번호로 쥐므로 화면이 밀려도 같은 줄을 가리킵니다. 스크롤백이 가득 차 그 줄이 밀려나면 맨 위 줄에 붙습니다.
  - 출력이 와서 커서 줄이 화면 위로 밀려나면 그 줄이 맨 위 줄에 머물도록 화면이 따라 올라갑니다(커서 줄은 늘 보입니다). 커서 줄이 보이는 동안에는 화면을 움직이지 않습니다.
  - 복사 모드 중에는 `scroll-to-bottom = output`이어도 출력이 와서 맨 아래로 끌지 않습니다.
  - 창 크기를 바꿔 줄이 다시 접히면 커서와 고르기 시작점은 줄 번호가 아니라 이어진 줄 안의 글 위치로 옮겨 같은 글자를 가리킵니다(스크롤백이 가득 차 맨 위가 잘리는 크기 바꿈에서는 어긋날 수 있습니다).
- 하지 않는 것: WezTerm에 없는 `W B E`·문단 `{ }`(WezTerm 문서의 기본 묶음에 없어 넣지 않았습니다. 원하면 `copy_mode/…`로 다른 동작에 묶을 수는 있으나 해당 동작이 없습니다), vi 명령으로 글 고치기, 찾기 때 정규식·대소문자 구분(화면 찾기와 같은 규칙이라 글자 그대로, ASCII 대소문자 무시), 막대에 방향 표시(`/`·`?`는 막대 모양이 같습니다). 마우스는 모드 중에도 평소처럼 보고·고르기를 하며(고르면 커서 표시를 덮고 다음 키에서 되돌아옵니다) 프로그램에 마우스 보고도 갑니다.
- 찾기(`/ ? n N`): WezTerm 문서의 기본 복사 모드 키 표에는 이 키들이 없습니다(WezTerm은 찾기를 별도 모드로 둡니다). vi를 따른 Kkaebi의 정함입니다. 맞는 규칙은 화면 찾기와 같습니다(`search-*` 색으로 강조, 글자 그대로 찾기). 막대가 열려 있는 동안은 막대가 키를 받고 키는 프로그램에 가지 않으며, 입력기를 켜 한글을 칠 수 있습니다(확정한 글만 들어갑니다). `f F t T`는 글자 하나를 기다리는 동안 다음 키를 받고(`Esc`로 취소), `;` `,`로 `t` `T`를 되풀이할 때는 바로 옆 글자를 건너뜁니다(vim과 같게. WezTerm이 같은지는 확인하지 못했습니다).
- 확인한 것은 단위 시험(커서 움직임·낱말·고르기·넓은 글자·이어진 줄·스크롤 복원·출력 중 고정과 화면 따라가기·크기 바꿈, 키 테이블이 모든 키를 먹는지)까지입니다. 복사 모드 커서의 CPU·GPU 같은 픽셀은 GPU가 있는 기계에서만 시험이 돕니다. 실제 창(한글 입력 소스, 탭 제목 표시, 클립보드)에서는 아직 보지 않았습니다.

## 앱 메뉴: 기본 터미널로 지정

macOS 앱 메뉴의 `Kkaebi를 기본 터미널로 지정`(`보안 키보드 입력` 아래)은 Ghostty 1.4.0처럼 UTType `public.unix-executable`(`.command` 같은 실행 파일을 여는 앱)의 기본 앱을 이 앱 묶음으로 정하게 시스템에 요청합니다(`NSWorkspace.setDefaultApplication(at:toOpen:)`). 이미 기본이면 항목이 꺼집니다(앱이 앞으로 올 때마다 다시 읽습니다). 앱 묶음이 아니면(`cargo run`) 지정하지 못하고 알림 띠가 이유를 알립니다. 설정 키는 없습니다. 시스템이 거부하거나 실패하면 알림 띠로 알립니다(Ghostty는 경고 창). 시스템이 거부한 이유 글은 읽지 않고 성공 여부만 씁니다. 확인 창은 시스템이 띄울 수 있고 앱은 따로 묻지 않습니다(Ghostty도 같음).

## 색 구성표 보고

설정 키는 없고, Ghostty처럼 프로그램(nvim 등)이 밝음·어두움을 알 수 있게 합니다.

- `CSI ? 996 n`으로 지금 구성표를 묻습니다. 답은 `CSI ? 997 ; 1 n`(어두움) 또는 `CSI ? 997 ; 2 n`(밝음)입니다. 읽기 전용 칸에서도 답합니다.
- DEC 모드 2031(`CSI ? 2031 h`로 켜고 `l`로 끔)을 켜 두면 구성표가 바뀔 때 같은 `CSI ? 997 ; 1|2 n`을 알립니다. 켠 직후에는 알리지 않고(물어서 알아야 함), 같은 값이 또 오면 다시 보내지 않으며, 초기화(RIS)는 모드를 끕니다.
- DEC 모드 2033(`CSI ? 2033 h`로 켜고 `l`로 끔)을 켜 두면 켠 직후에 지금 보이는지(`CSI ? 999 ; 1|2 n`, 1은 보임, 2는 안 보임)를 한 번 알리고, 그 뒤로는 창이 가려지거나 다시 보일 때와 보던 탭이 바뀔 때 바뀐 칸에 알립니다. 같은 상태가 또 오면 보내지 않고, 초기화(RIS)는 모드를 끕니다.
- `CSI ? 998 n`으로 지금 보이는지를 묻습니다(Ghostty 1.4). 답은 위와 같은 `CSI ? 999 ; 1|2 n`이고, 모드 2033을 켜지 않아도 답합니다. 읽기 전용 칸에서도 답합니다.
- 구성표는 테마 바탕색이 아니라 시스템 모양입니다(`theme = light:…,dark:…`가 없어도, 테마가 하나뿐이어도 시스템이 바뀌면 알립니다). `window-theme = light|dark`로 고정한 창은 그 값이 구성표이고 시스템 모양이 바뀌어도 알리지 않습니다. 새 칸은 지금 구성표로 시작합니다.
- 알림은 열린 모든 칸 가운데 모드를 켠 칸에만 갑니다.

## 마우스 포인터 모양(OSC 22)

설정 키는 없고, Ghostty처럼 프로그램이 `OSC 22 ; 이름 BEL`(또는 `ST`)로 마우스 포인터 모양을 정합니다(예 `printf '\033]22;crosshair\033\\'`).

- 이름은 Ghostty와 같습니다: W3C CSS cursor 이름(`pointer`, `text`, `crosshair`, `col-resize`, `zoom-in` 등 34가지)과 xterm·foot 별칭(`left_ptr`, `hand`, `xterm`, `watch`, `fleur` 등). 대소문자를 구분합니다. 모르는 이름과 64바이트가 넘거나 제어 문자가 든 이름은 무시하고 모양을 그대로 둡니다.
- 이름이 비어 있으면(`OSC 22 ; BEL`) 정한 모양을 지웁니다. 초기화(RIS, `printf '\033c'`)와 "터미널 초기화" 동작도 지웁니다.
- 모양은 칸마다 들고 있고, 마우스가 그 칸의 글 영역 위에 있을 때만 창 포인터에 적용합니다. 칸을 옮기거나 탭 줄·칸 사이 틈으로 나가면 그 칸의 모양을 쓰지 않습니다. 정한 모양이 없으면 Ghostty처럼 I자(`text`)입니다. 마우스 보고 모드가 켜져 있는 칸만 화살표입니다.
- Cmd(Linux는 Ctrl)를 누른 채 링크 위에 있을 때의 손가락 모양이 프로그램이 정한 모양보다 앞섭니다(Ghostty와 같습니다).
- 마우스 보고 모드(X10·버튼·움직임, `?1000h` 등)를 켜거나 끄면 프로그램이 앞서 정한 모양을 지웁니다. 지운 뒤에는 켠 칸이 화살표(`default`), 끈 칸이 I자(`text`)로 돌아갑니다(Ghostty와 같습니다). 모양은 모드 자체만 보므로 Shift를 누르거나 `mouse-reporting`을 꺼도 바뀌지 않습니다(Shift의 I자는 아래). 모드를 바꾼 뒤에 정한 모양은 남습니다. 같은 상태의 모드를 다시 켜는 것은 모드가 바뀌지 않아 지우지 않습니다.
- 사각 고르기 수식 키(macOS는 Option, 그 밖에는 Ctrl 또는 Super와 Alt)를 누르면 마우스가 고르기를 하게 될 때 포인터가 십자(`crosshair`)가 됩니다. 프로그램이 정한 모양과 Shift의 I자보다 앞서고, 링크 위의 손가락과 칸 끌기 손잡이가 그보다 앞섭니다. 마우스 보고 모드가 켜진 칸에서는 Option+Shift일 때만 십자가 됩니다(Ghostty `keyToMouseShape`와 같습니다). 마우스를 숨긴 동안은 모양을 바꾸지 않습니다. 사각 고르기는 아래 "사각 고르기"를 보십시오.
- Shift를 누르면 포인터가 I자(`text`)가 되고, 떼면 프로그램이 정한 모양(없으면 I자, 마우스 보고 중이면 화살표)으로 돌아갑니다. Ghostty처럼 `mouse-shift-capture`는 보지 않아, Shift를 눌러도 프로그램이 마우스를 계속 받는 때(`true`·`always`)에도 I자가 됩니다. 링크 위의 손가락이 가장 앞서고, 입력 중 마우스 숨김(`mouse-hide-while-typing`)으로 포인터가 숨은 동안은 Shift가 모양을 바꾸지 않습니다. 수식 키를 누르거나 뗄 때 모양을 다시 정합니다.

## 분할 칸 누르기

설정 키는 없고, Ghostty처럼 고르지 않은 분할 칸을 왼쪽 단추로 누르면 그 칸만 고르고 누름은 보내지 않습니다.

- 짝이 되는 떼기도 보내지 않습니다.
- 마우스 보고를 켠 프로그램(vim·tmux)은 칸 고르기 클릭을 받지 않고, 글 고르기·`cursor-click-to-move`·두 번 누르기 횟수에도 세지 않습니다.
- 고른 칸을 누르는 것(그 칸을 두 번째 누르는 것 포함)은 평소와 같습니다.
- 오른쪽·가운데 단추는 칸을 고른 뒤 평소처럼 보냅니다.
- 창이 뒤에 있다가 이 누름으로 앞에 오는 경우도 고른 칸이 아니면 삼킵니다. Ghostty macOS는 이때 누름을 넘기지만, winit은 창이 앞에 왔다는 알림을 그 누름보다 먼저 주는 것으로 보여(소스를 읽은 추정이고 재지 않았습니다) 두 경우를 가르지 못합니다. GTK판 Ghostty와 같은 동작입니다.

## 두 번·세 번 누르기 고르기

설정 키는 `selection-word-chars`뿐이고, Ghostty 1.4 `Screen.selectWord`·`selectLine`과 같습니다.

- **두 번 누르기(낱말)**:
  - 누른 칸이 경계 글자(`selection-word-chars`)면 이어진 경계 글자 구간만, 아니면 이어진 낱말 글자 구간만 고릅니다. 그래서 `foo  bar`의 두 공백 가운데를 누르면 공백 두 칸이고, ` 'abc' `의 따옴표를 누르면 따옴표와 앞 공백입니다.
  - 글을 찍지 않은 칸은 늘 경계라 거기서 끊기고, 눌러도 아무것도 고르지 않습니다. 공백만 찍은 줄은 줄 전체가 하나의 경계 구간입니다.
  - 줄 끝을 넘는 것은 그 줄이 다음 줄로 이어질 때(창 폭에서 접힌 줄)만입니다.
  - 넓은 글자의 뒤 칸과 줄 끝 자리표시 칸은 그 글자의 칸으로 봅니다.
  - 엔진의 옛 짝 괄호 누르기(괄호 안까지 고르기)는 없습니다. URL 위 두 번 누르기는 아래 절입니다.
- **세 번 누르기(줄)**:
  - 접힌 줄을 이어 한 줄로 보고, 앞뒤의 빈칸·탭·빈 칸을 뺀 첫 글자부터 마지막 글자까지만 고릅니다.
  - 셸 통합(OSC 133)이 있으면 누른 칸의 종류(프롬프트·입력·출력)가 바뀌는 곳에서 끊습니다. 프롬프트 줄을 세 번 누르면 입력만(`$ ` 제외), 출력을 누르면 출력만 고릅니다. 표시 없는 칸은 출력입니다.
  - 줄에 글이 하나도 없으면(빈 줄, 쓰지 않은 칸만 있는 줄) 아무것도 고르지 않습니다. 줄을 이은 끝에 줄바꿈은 붙지 않습니다.
- **끌기**:
  - 낱말은 누른 칸에서 끈 칸 쪽으로 가며 처음 글이 있는 칸의 낱말부터 끈 칸의 낱말까지, 줄은 누른 줄에서 끈 줄까지 같은 규칙으로 늘어납니다.
  - 끈 줄이 글 없는 줄이면 Ghostty는 그 움직임을 버리고 앞서 고른 것을 그대로 두지만, Kkaebi는 고르기가 상태 없이 범위를 셈하므로 그 빈 줄 전체까지 고릅니다(아직 같지 않음). 누른 줄이 글 없는 줄이면 줄 전체를 씁니다.

## 명령 출력 고르기와 링크 두 번 누르기

설정 키는 없고 Ghostty 1.4와 같습니다.

- ⌘(macOS가 아니면 Ctrl)를 누른 채 세 번 누르면 줄 대신 누른 자리의 명령 출력 구간 전체를 고릅니다(Ghostty `SelectionGesture`의 `output`).
  - 셸 통합(OSC 133)이 있어야 합니다.
  - 구간은 그 명령의 프롬프트부터 다음 프롬프트 바로 위 줄까지에서 프롬프트·입력·빈 칸을 건너뛴 첫 글자부터 마지막 글자까지입니다(Ghostty `Screen.selectOutput`). 위에 프롬프트가 없으면(셸 통합 전의 출력) 화면 맨 위부터 다음 프롬프트 바로 위까지입니다.
  - 프롬프트·입력 위에서는 아무것도 새로 고르지 않습니다.
  - 누른 채 끌면 끈 자리의 명령 출력까지 구간 단위로 늘어나고, 사각 수식 키는 보지 않습니다.
  - macOS의 Ctrl+누르기는 지금처럼 메뉴입니다.
- 두 번 누른 자리가 화면 글의 URL이면 낱말 대신 그 URL 전체(접힌 줄 포함)를 고릅니다(Ghostty `Surface.zig`의 `linkAtPin(pin, null)`). 수식 키는 보지 않고, 프로그램이 OSC 8로 단 링크는 보지 않습니다(Ghostty와 같음). `link-url = false`면 보통 낱말 고르기입니다. 누른 칸을 벗어나 끌면 Ghostty처럼 누른 칸의 낱말부터 낱말 단위로 늘어납니다(링크 고르기는 풀립니다).
- 링크 열기(⌘-클릭, macOS가 아니면 Ctrl-클릭):
  - Ghostty처럼 누를 때가 아니라 같은 칸에서 뗄 때 엽니다. 누름은 평소처럼 고르기로 가므로 출력 속 URL 위에서도 ⌘+세 번 누르기로 명령 출력을 고를 수 있습니다.
  - 연속 누르기(앞 누름과의 간격이 안이고 처음 누른 자리에서 픽셀 거리가 칸 너비 이하인 누름. 네 번째부터는 세 번째에 머뭅니다)에서는 그 첫 번째 뗌에서만 엽니다(Ghostty는 떼는 때마다 엽니다).
  - 끌어서 다른 칸에서 떼거나 수식 키를 먼저 떼면 열지 않습니다. 한 칸 안에서 끌어 그 칸이 골라졌으면(칸 너비의 60%를 넘겨 끈 경우) 같은 칸에서 떼도 끈 것이라 열지 않습니다(Ghostty `left_click_dragged`).
  - 마우스 보고 중인 프로그램(vim·tmux) 안에서는 전처럼 누를 때 열고 누름·뗌을 프로그램에 보내지 않습니다.

## 사각 고르기

설정 키는 없고, Ghostty처럼 수식 키를 누른 채 끌면 줄을 따라가지 않고 두 끝점이 이루는 사각(세로 덩어리) 안의 칸만 고릅니다. 표나 로그의 한 열만 복사할 때 씁니다.

- 수식 키: macOS는 Option 하나, 그 밖에는 Ctrl(또는 Super)과 Alt를 함께 누릅니다(Ghostty `surface_mouse.zig`의 `isRectangleSelectState`). 누르는 동안 포인터는 십자입니다([마우스 포인터 모양](#마우스-포인터-모양osc-22)).
- 같은 자리를 빠르게 이어 누르면 두 번은 낱말, 세 번은 줄을 고르고 네 번째 이후에도 줄 그대로입니다(한 번으로 돌아가지 않음). 이어지는 누름인지는 `click-repeat-interval` 안이고 처음 누른 자리에서 픽셀 거리가 칸 너비(그 칸의 글자 너비) 이하인지로 가르며, 칸이 다르더라도 그 거리 안이면 이어집니다(Ghostty `Surface.zig`의 `max_distance`).
- macOS 트랙패드를 강하게 누르면(force click) 왼쪽 단추를 누른 채일 때 처음 누른 칸의 낱말을 고르고 그 끌기는 끝납니다(Ghostty `mousePressureCallback`).
  - 단추를 놓을 때까지 더 움직여도 고르기를 늘리지 않습니다. 마우스 보고 중인 프로그램 안에서는 누름이 프로그램에 가므로 하지 않습니다.
  - 이어서 시스템 사전 말풍선을 마우스 아래 낱말(낱말 시작 칸의 글자 기준선)에 띄웁니다(Ghostty `quickLook`). 시스템 설정의 "힘주어 클릭"(`com.apple.trackpad.forceClick`)이 꺼져 있거나 보안 입력 중이거나 암호 입력 중으로 보이는 칸이거나 낱말이 비어 있으면 띄우지 않습니다.
  - 말풍선 글자는 터미널 글꼴이 아니라 시스템 기본입니다(Ghostty는 터미널 글꼴).
  - 세 손가락 탭 조회는 winit이 이벤트를 주지 않아 없습니다. 실제 트랙패드로 확인하지는 못했습니다.
- 끌 때마다 그 순간의 수식 키로 사각 여부를 정합니다. 끄는 도중에 수식 키를 누르거나 떼면 다음 움직임부터 사각과 글자 고르기가 바뀝니다. 두 번(낱말)·세 번(줄) 누르기는 사각을 보지 않습니다.
- 누른 칸과 끝 칸을 넣을지는 칸 안의 자리가 정합니다(글자 고르기와 같고 Ghostty `SelectionGesture.zig`의 `dragSelection`과 같은 규칙입니다).
  - 칸 너비의 60% 왼쪽이 칸의 왼쪽, 나머지가 오른쪽이고, 오른쪽으로 끌면 누른 칸은 왼쪽을 눌러야, 끝 칸은 오른쪽에서 끌어야 들어갑니다(왼쪽으로 끌면 반대).
  - 한 칸 안에서 끌 때는 그 경계를 가로지르면 그 칸 하나를 고르고, 가로지르지 않거나 붙은 두 칸 사이 경계만 지나면 고른 것이 없습니다. 사각은 열만 봅니다. 한 번 누르고 끌지 않으면 고른 것이 없는 것은 그대로입니다.
  - 끌 때 포인터가 칸의 위·아래 가장자리 밖(위 끝 1픽셀 안이거나 그 위, 아래 끝 1픽셀 안이거나 그 아래)에 있으면 15ms마다 한 줄씩 스크롤하며 그 자리의 칸까지 고르기를 늘리고(Ghostty `autoscrollTick`과 같음, 포인터가 멈춰 있어도 계속), 칸 안으로 돌아오거나 단추를 놓으면 멈춥니다. 왼쪽·오른쪽 밖은 가장자리 칸에 붙습니다.
  - 마우스 보고 중인 프로그램 안에서는 누름이 프로그램에 가므로 고르지 않아 해당이 없고, 대체 화면은 스크롤백이 없어 스크롤하지 않습니다.
  - 실제 창에서 사람이 끌어 본 것은 아닙니다.
- 사각 가장자리에 넓은 글자(한글·이모지)가 걸치면 그 글자를 통째로 가져옵니다. 줄마다 직접 친 줄 끝 공백은 남기고(`clipboard-trim-trailing-spaces`가 켜져 있으면 복사하는 글에서 지웁니다), 끝의 빈 줄은 내지 않습니다.
- 마우스 보고 중인 프로그램에서는 지금처럼 Shift로 보고를 끊어야 고르기가 됩니다. 사각으로 고르려면 Option+Shift입니다.
- `macos-option-as-alt`와 상관없습니다. 마우스를 누르거나 끌 때의 Option은 늘 사각 수식 키이고, 그 설정은 키 입력에서 Option이 Alt로 가는지만 정합니다.
- 클릭으로 커서 옮기기(`cursor-click-to-move`)는 Ghostty처럼 수식 키를 보지 않습니다. Option을 누른 채 끌지 않고 한 번 누르면 고른 것이 없어 커서를 옮깁니다.
- 한계: 키보드로 사각 고르기를 늘리는 동작은 없습니다. 탭 글자는 복사하면 탭으로 남고 탭이 건넌 칸은 내지 않습니다(Ghostty는 건넌 칸을 공백으로 냅니다).

## 화면 가장자리 패널

kitty의 `panel` kitten·`launch --type=os-panel`처럼 화면 가장자리에 붙어 늘 떠 있는 터미널 창입니다(#970). 상태 표시 프로그램이나 늘 보이는 로그를 두는 쓰임입니다. 퀵 터미널(Ghostty)과 다른 점은 아래와 같습니다.

| | 퀵 터미널 | 패널 |
|---|---|---|
| 포커스를 잃으면 | 숨음(`quick-terminal-autohide`) | 그대로 있음 |
| 움직임 | 가장자리에서 미끄러져 들어옴 | 없음 |
| 크기 | 화면의 %·점 | 줄·칸 수나 점(`30px`) |
| 개수 | 하나 | `toggle_panel`의 것 하나 + 세션 파일의 `launch --type=os-panel` 최대 4개 |
| 닫기 | 숨기기만 | 칸의 프로그램이 끝나면 창이 닫힘(기본 `⌘W` 등 사람이 닫기도) |
| 창 상태 복원·`save_as_session` | 빠짐 | 빠짐 |

**띄우는 길은 사용자가 쓴 것뿐입니다.** ① 키 묶음의 `toggle_panel`(`keybind = global:ctrl+alt+p=toggle_panel`처럼), ② 세션 파일의 `launch --type=os-panel`(아래), 둘뿐입니다. 프로그램 출력(OSC)·제어 소켓(`btctl`)·AppleScript `perform action`으로는 띄우지 않습니다. 패널 칸의 입력·붙여넣기·보안 입력 규칙은 보통 칸과 같습니다(같은 칸 코드).

```
# 화면 아래에 두 줄짜리 패널로 htop을 띄우는 예
panel-edge = bottom
panel-lines = 2
panel-command = htop -d 10
keybind = global:ctrl+alt+p=toggle_panel
```

### 세션 파일의 `launch --type=os-panel`

```
launch --type=os-panel --os-panel edge=bottom --os-panel lines=2 --os-panel margin-left=8 htop -d 10
```

kitty 문법 그대로 `--os-panel 이름=값`을 되풀이합니다(`--os-panel=이름=값`도 됨).

- 값은 위 `panel-*`와 같은 이름·뜻입니다(`edge`·`layer`·`lines`·`columns`·`margin-top|left|bottom|right`, `_`도 받음).
- 옵션 뒤 첫 낱말이 프로그램이고 그 뒤는 모두 인자 배열입니다(셸 문자열로 잇지 않음, `$변수`는 옵션 쪽에서만 풀림).
- `--title`·`--cwd`·`--env`는 칸에 적용됩니다.
- 세션 파일 하나에 패널은 4개까지입니다.
- 패널은 탭·창 배치(`layout`)에 들지 않고, 창이 하나라도 열렸을 때 포커스를 가져오지 않고 열립니다.
- **옵션 하나라도 읽지 못하거나 이 앱이 하지 않는 것이면 그 줄 전체를 경고하고 버립니다**(반쯤 된 패널을 열지 않음).

### kitty 옵션과 macOS

kitty v0.51.1의 `kittens/panel/main.py`·`simple_cli_definitions.py`(옵션 문서)·`glfw/cocoa_window.m`(`_glfwPlatformSetLayerShellConfig`)으로 옵션마다 macOS에서 뜻이 있는지 읽은 결과입니다. 실제 kitty를 띄워 재지는 않았습니다.

| kitty 옵션 | macOS에서 | 이 앱 |
|---|---|---|
| `--edge` `top` `bottom` `left` `right` `center` `none` `center-sized` | 됨(보이는 영역 = 메뉴 막대·Dock 뺀 영역에 놓음) | 함 |
| `--edge=background`·`--layer=background` | 됨(바탕 화면 층 `kCGDesktopWindowLevel`) | 하지 않음(바탕 화면 뒤 위젯은 범위 밖) |
| `--lines`·`--columns` | 됨 | 함(칸·`px`, `0`은 끝까지) |
| `--margin-top`·`--margin-left`·`--margin-bottom`·`--margin-right` | 됨(문서: macOS와 Wayland) | 함(문서의 뜻대로. kitty 코드를 읽으면 여백만큼 패널 높이도 줄이는 것으로 보이는데 여기서는 문서대로 크기를 두고 자리만 옮김) |
| `--layer` `bottom` `top` `overlay` | 됨(NSWindow 층에 대응: `bottom`=보통−1, `top`=팝업 메뉴−2, `overlay`=팝업 메뉴−1) | `bottom`=보통 창 아래(winit `AlwaysOnBottom`, kitty와 같은 층), `top`·`overlay`=보통 창 위(winit `AlwaysOnTop`, 플로팅 층). 메뉴 층까지는 못 올림 |
| `--focus-policy` | `not-allowed`는 키 창이 못 됨, `exclusive`·`on-demand`는 같음 | 하지 않음: 포커스를 막으려면 `NSWindow`의 `canBecomeKeyWindow`를 바꾸는 하위 클래스가 필요한데 vendor/winit에 새 네이티브 코드를 더해야 합니다. 패널은 늘 포커스를 받을 수 있습니다 |
| `--hide-on-focus-loss` | 됨 | 하지 않음(퀵 터미널이 그 일이고, 이 둘을 가르는 것이 패널의 뜻) |
| `--grab-keyboard` | 안 됨(문서: Apple이 허가 없이 못 하게 함) | 하지 않음 |
| `--exclusive-zone`·`--override-exclusive-zone` | 무시(문서: "Ignored on X11 and macOS") | 하지 않음 |
| 다른 창을 밀어내는 영역(Dock 패널) | 안 됨(kitty 문서: macOS에서 도킹 패널은 다른 창이 덮는 것을 막지 못함, Apple이 API를 주지 않음) | 하지 않음. 그래서 패널은 메뉴 막대처럼 자리를 차지하지 않고, 최대화한 앱 창이 패널 자리까지 덮을 수 있습니다 |
| `--output-name` | 됨(화면 이름으로 고름) | 하지 않음(`panel-screen`으로 앞 창·마우스·메뉴 막대 화면 중 고름) |
| `--class`·`--app-id`·`--name` | macOS에서는 없음(`condition=not is_macos`) | 하지 않음 |
| `--config`·`--override` | kitty 설정 파일을 따로 읽음(kitten 전용) | 하지 않음(패널은 이 앱의 설정을 그대로 씀) |
| `--single-instance`·`--instance-group`·`--toggle-visibility`·`--if-running`·`--listen-on`·`--move-to-active-monitor`·`--start-as-hidden`·`--hold`·`--detach` 등 kitten 프로세스 옵션 | 됨(kitten 한 프로세스를 정하는 옵션) | 하지 않음(`toggle_panel`이 보이고 숨기기를 맡고, 보일 때 `panel-screen`을 다시 고름) |
| macOS의 `hide_from_tasks`(Dock·앱 전환 목록에서 숨김), 창 크기 조절 불가 | 패널 kitten이 켬 | 하지 않음(활성화 방식은 앱 전체의 것) |
| 모든 Space에 두기·창 순환 제외(`CanJoinAllSpaces`·`Stationary`·`IgnoresCycle`) | kitty가 켬 | 함: 패널이 키 창이 된 직후 달립니다(퀵 터미널의 Space 동작과 같은 방법). **포커스를 한 번도 받지 않은 패널에는 달리지 않습니다** |

**실제 창에서 확인하지 못했습니다.** 위 동작은 코드와 kitty 원본을 읽고 정한 것이고, 순수 계산(자리·크기·옵션 읽기)은 시험이 지킵니다.

확인하지 않은 것:

- 전체 화면 앱의 Space 위에 뜨는지
- 여러 모니터에서 고른 화면이 맞는지
- 배율이 다른 화면으로 옮기면 크기가 맞는지
- 층 `top`에서 다른 앱 창과의 앞뒤
- `bottom` 층 패널이 포커스를 받는지
- 패널의 줄·칸 수는 패널 창의 글꼴 크기(설정 `font-size`)·패딩·탭 줄 높이를 더해 점으로 환산하는데, 환산한 크기가 실제 창에서 정확히 그 줄 수가 되는지

## kitty 세션 파일

kitty처럼 탭·칸·작업 폴더·실행할 명령을 **손으로 써 둔 파일**로 시작합니다(#934). 창 상태 복원(`window-save-state`)은 지난번 창을 자동으로 되살리고, 세션 파일은 늘 같은 배치(예: 에이전트 CLI 여러 칸)로 열 때 씁니다.

```
# ~/dev/myproject/launch.session
layout tall
cd ~/dev/myproject
launch --title "Edit" /usr/bin/nvim
launch --title "Build"
launch --title "Log" /usr/bin/tail -f /path/to/project/log/file
```

`kkaebi --session ~/dev/myproject/launch.session`으로 열고, 늘 쓰려면 설정에 `startup-session = ~/dev/myproject/launch.session`을 둡니다. 원본은 kitty `docs/sessions.rst`와 `kitty/session.py`의 `parse_session`입니다.

### 읽는 규칙

- 한 줄에 명령 하나, `#`로 시작하는 줄과 빈 줄은 건너뜁니다. 줄 나눔은 kitty처럼 파이썬 `splitlines()`와 같아서 `\r`·`\v`·`\f`·U+2028 등도 줄 끝입니다.
- 첫 낱말이 명령이고 나머지는 그 값입니다. `$이름`·`${이름}`은 `launch`의 **인자**와 `set_layout_state`를 뺀 모든 곳에서 풉니다(`$$`는 `$`, 없는 변수는 그대로). 예: `launch --cwd=$X prog $Y`에서 `$X`는 풀고 `$Y`는 그대로입니다.
- 파일 앞에 `new_tab` 없이 쓴 줄은 처음 탭에 적용됩니다. 칸이 없는 탭에 `new_tab`이 이어지면 그 빈 탭은 버립니다. 끝까지 칸이 없는 탭에는 기본 셸 칸 하나가 뜹니다(kitty와 같음).
- **모르는 줄과 틀린 줄은 경고하고 넘어갑니다.** kitty는 모르는 줄이 있으면 파일 전체를 버리고 기본 셸로 시작하지만, 여기서는 줄 번호가 붙은 경고(`세션 파일 …: 3번째 줄: …`)를 로그에 남기고 나머지를 씁니다. 경고는 100개까지만 적습니다.
- 세션 파일을 읽지 못하면(없음·보통 파일이 아님·UTF-8이 아님·1MiB 초과) 이유를 로그에 남기고 세션 없이 시작합니다(그 경우의 창 상태 복원은 평소대로).

### 지원하는 줄

| 줄 | 하는 일 |
|---|---|
| `new_tab [제목]` | 새 탭. 제목을 쓰면 탭 제목(`set_tab_title`과 같은 상태)이고 없으면 칸 제목을 따릅니다 |
| `new_os_window [제목]` | 새 창. 이 줄 앞의 정의는 앞 창에, 뒤는 새 창에 적용됩니다. 줄 뒤의 글은 kitty처럼 그 창 첫 탭의 제목입니다 |
| `layout 이름[:옵션]` | 지금 탭의 칸 나누기(아래 대응표). 모르는 이름은 경고하고 앞 레이아웃을 씁니다 |
| `cd [경로]` | 이 탭에서 이어서 만드는 칸의 작업 폴더. `~`를 풀고 **상대 경로는 세션 파일이 있는 폴더 기준**입니다(kitty와 같음). 경로 없는 `cd`는 세션 파일 폴더입니다. 폴더가 없으면 경고하고 기본 폴더로 띄웁니다 |
| `launch [옵션] [프로그램 [인자…]]` | 칸을 하나 만듭니다. 프로그램이 없으면 기본 셸(설정 `command`가 있으면 그것)입니다 |
| `title 글` | 다음에 만드는 칸 하나의 제목(`set_surface_title`과 같은 상태) |
| `focus` | 이 탭을 처음 탭으로, 지금까지 만든 마지막 칸을 처음 고른 칸으로 |
| `focus_tab 번호` · `focus_tab title:이름` | 시작할 때 고를 탭(번호는 0부터, 이름은 정확히 같은 탭 제목). kitty의 다른 매치식은 경고하고 무시합니다 |
| `focus_matching_window var:이름=값` | `launch --var 이름=값`을 단 첫 칸을 "지금 칸"으로(다음 `launch --location`의 붙일 곳). 다른 매치식은 무시 |
| `os_window_title 글` | 그 창의 제목(`set_window_title`과 같은 상태) |

**`launch` 옵션:**

- `--title 글`(`--window-title`도 같음)
- `--cwd 경로`(`~`·상대 경로는 세션 파일 폴더 기준. `current`·`last_reported`·`oldest`·`root`는 지원하지 않음)
- `--env 이름=값`(여러 번), `--var 이름=값`
- `--location=vsplit|hsplit|split|before|first|after|neighbor|last|default`와 `--bias 숫자`(둘은 `splits` 레이아웃에서만 뜻이 있고 아래에)
- `--type=window`(탭·창은 `new_tab`·`new_os_window`로 만들므로 다른 값은 그 줄을 무시. 단 `--type=os-panel`은 화면 가장자리 패널로 열립니다: 위 "화면 가장자리 패널" 절)
- 그 밖의 옵션(`--hold`·`--keep-focus`·`--copy-env` 등)은 경고하고 무시합니다.
- 값을 받는 옵션으로 아는 이름은 kitty `launch.py`의 옵션 목록(30개와 `-w`)이고, 목록에 없는 `--옵션`은 값 없는 깃발로 봅니다.
- 옵션 뒤 첫 낱말이 프로그램이고 그 뒤는 모두 그 프로그램의 인자입니다(`--` 뒤도).

**명령은 인자 배열로 갑니다.** 낱말은 셸처럼 나눕니다(`'…'`, `"…"`, 따옴표 밖의 `\글자`, ANSI-C `$'…'`). 나눈 낱말은 프로그램과 인자 배열 그대로 칸에 넘기고, 셸 명령 문자열로 이어 붙이지 않습니다(설정 `command`가 `/bin/sh -c`를 거치는 것과 다릅니다). 그래서 `launch sh -c "a; b"`의 `a; b`는 한 인자이고, 파이프·리디렉션을 쓰려면 `sh -c`를 직접 쓰면 됩니다.

**알아듣지만 하지 않는 줄(경고하고 무시):** `enabled_layouts`, `set_layout_state`, `resize_window`, `focus_os_window`, `os_window_size`, `os_window_position`, `os_window_class`, `os_window_name`, `os_window_state`. 창 크기·자리·종류는 우리 `window-width`·`window-height`·`window-position-*`·`maximize`·`fullscreen` 설정을 따릅니다. 이 밖의 모르는 줄도 같은 경고입니다.

### `layout` 대응표

Kkaebi의 칸 나누기는 이진 분할 트리(좌우·위아래)와 칸 하나 확대(`toggle_split_zoom`)입니다. kitty 레이아웃은 아래처럼 옮깁니다. 줄이 없으면 `tall`입니다(kitty 세션 파서도 `enabled_layouts`가 비면 `tall`을 씁니다. kitty 기본 설정이 시작 레이아웃을 무엇으로 두는지는 이 값을 정할 때 확인하지 않았습니다).

| kitty | 우리 배치 |
|---|---|
| `tall` | 첫 칸이 왼쪽 절반, 나머지는 오른쪽에 위아래로 같은 크기. 옵션 `bias=10~90`(주 영역 몫, 기본 50), `full_size=n`(주 영역 칸 수, 주 영역 안에서는 나란히), `mirrored=y`(주 영역을 오른쪽에) |
| `fat` | `tall`을 90도 돌린 것: 첫 칸이 위쪽 절반, 나머지는 아래에 좌우로 같은 크기. 같은 옵션 |
| `horizontal` | 모든 칸을 좌우로 같은 폭 |
| `vertical` | 모든 칸을 위아래로 같은 높이 |
| `grid` | kitty `calc_grid_size`와 같은 줄 수·줄마다 칸 수(위에서 아래로 채움: 4칸 2x2, 3칸 1+2, 5칸 2+3). 칸 수가 8처럼 어중간하면 kitty 식 그대로 2+2+4가 됩니다 |
| `stack` | 모든 칸이 한 탭에 있고 고른 칸만 크게(확대 상태). 확대를 풀면 좌우 같은 폭으로 보입니다. 칸이 하나면 확대가 아닙니다 |
| `splits` | `launch --location`·`--bias`로 칸마다 붙일 곳을 정합니다. `vsplit`은 지금 칸을 좌우로 나눠 새 칸을 오른쪽에, `hsplit`은 위아래로 나눠 새 칸을 아래에 둡니다(기본은 `vsplit`). `before`·`first`는 새 칸이 앞(왼쪽·위)입니다. `--bias n`은 새 칸이 차지할 몫(%, 기본 50). `split`(kitty는 칸의 가로세로로 고름)은 `vsplit`으로 읽습니다. "지금 칸"은 방금 만든 칸이고 `focus_matching_window var:…`로 바꿉니다 |

레이아웃 이름 뒤의 옵션 가운데 위에 없는 것(예: `grid:…`의 옵션, `splits:split_axis=…`, `proportional`)은 경고하고 무시합니다. `launch --location`이 `splits` 밖에서 하는 일(kitty는 레이아웃마다 다름)은 하지 않습니다. 칸 크기를 `bias`로 키우고 줄이는 것은 `tall`·`fat`·`splits`의 위 설명만 지원하고, 다른 레이아웃에서는 무시합니다. 나눈 비율은 시작 모양이고 이후 `resize_split`·끌기로 평소처럼 바꿉니다.

### 상한(실수로 수천 개를 열지 않게)

| 대상 | 상한 | 넘으면 |
|---|---|---|
| 파일 크기 | 1MiB | 파일 전체를 읽지 않고 세션 없이 시작 |
| 창(`new_os_window`) | 8 | 이후 창은 만들지 않음(경고 한 번) |
| 탭(모든 창 합) | 64 | 다음 `new_tab`·`new_os_window` 전까지의 줄을 무시(경고 한 번) |
| 칸(탭마다) | 32 | 그 `launch` 줄을 무시 |
| 칸(전체) | 256 | 그 `launch` 줄을 무시하고 이후 탭은 만들지 않음 |
| `--env`(칸마다) | 64 | 나머지는 버림 |

### 창 상태 복원과 같이 켰을 때

`window-save-state`는 기본이 켜져 있어서 둘이 부딪칩니다.

- **세션 파일(`startup-session`·`--session`)을 정했으면 그 실행에서는 세션 파일이 이기고 지난 창 상태는 불러오지 않습니다.**
- 끌 때 창 상태를 적는 것은 그대로라 다음 켤 때 세션을 쓰지 않으면 이 실행의 창이 되살아납니다.
- 세션 파일을 못 읽었을 때만 평소처럼 복원합니다.
- 근거: kitty는 `restore_session_after_logout`(기본 끔, 로그아웃 때 저장한 것)이 `startup_session`보다 앞서고 명령줄 `--session`이 있으면 복원을 건너뜁니다(`main.py`의 `logout_snapshot_to_restore`·`_run_app`). Ghostty에는 세션 파일이 없습니다. Kkaebi는 복원이 기본으로 켜져 있어 kitty처럼 복원이 이기면 `startup-session`이 두 번째 실행부터 쓸모없어지므로 설정한 사람의 뜻을 앞세웠습니다([ADR-104](decisions.md#adr-104-세션-파일은-설정과-같은-신뢰로-사용자가-쓴-파일에서만-읽고-프로그램-출력이나-소켓으로는-불러오지-않는다)).
- 설정 `startup-session`은 `-e`·`--cwd`가 있으면 쓰지 않지만 `--session`은 `-e`보다 앞서 `-e`의 프로그램을 무시합니다(kitty `--session` 설명과 같음).

### 쓰기와 불러오기(`save_as_session`·`goto_session`)

kitty처럼 지금 배치를 세션 파일로 쓰고(#958), 키로 세션 파일을 엽니다. 쓴 파일은 위 "읽는 규칙"으로 다시 읽으면 같은 배치가 열립니다(왕복 시험이 있습니다). 원본은 kitty `session.py`의 `save_as_session`·`goto_session`입니다.

```
keybind = ctrl+shift+s=save_as_session
keybind = ctrl+shift+o=goto_session:~/dev/myproject/launch.session
```

- **`save_as_session`** (메뉴 "셸 › 세션 파일로 저장…", 팔레트 "세션 파일로 저장…"): 경로가 없으면 입력 막대(`세션 파일 ›`)로 묻고, `save_as_session:경로`처럼 경로를 주면 묻지 않습니다. `~`를 풀고 **상대 경로는 설정 폴더(`~/.config/kkaebi`) 기준**입니다(`goto_session`과 같은 기준). 입력 막대에 친 이름에 점이 없으면 kitty처럼 `.kitty-session`을 붙입니다. 폴더면 거절하고, 이미 있는 파일이면 확인 막대로 묻고 덮습니다. 폴더가 없으면 만듭니다.
- **쓰는 것:**
  - 모든 창의 탭 제목·창 제목
  - 탭마다 분할 배치(`layout splits`와 `launch --location=vsplit|hsplit`·`--bias`). 앞 칸이 아닌 칸을 나누는 배치는 `--var=bt_slot=번호`와 `focus_matching_window var:bt_slot=번호`로 씁니다.
  - 칸마다 작업 폴더(칸을 띄운 프로세스, 곧 셸의 폴더. 셸이 OSC 7로 알린 폴더는 프롬프트에 있거나 셸이 아무것도 돌리지 않을 때만 씁니다. 셸이 돌리는 프로그램의 폴더는 쓰지 않습니다. kitty와 같음)와 사람이 붙인 칸 제목
  - **칸을 띄운 명령(프로그램과 인자 배열)**: `-e`나 세션 파일의 `launch`처럼 부른 쪽이 정한 것만이고, 설정 `command`로 뜬 기본 칸은 적지 않습니다(다시 열 때 설정 `command`가 쓰이게).
- **쓰지 않는 것:** 칸 안의 셸이 띄운 프로그램(전경 프로세스)의 명령줄(kitty `--use-foreground-process`는 하지 않습니다. 지우던 `rm` 같은 명령이 열 때마다 다시 돌 수 있어서), 환경 변수 값(kitty는 `--env`로 씁니다. 비밀이 들어 있을 수 있어 쓰지 않습니다), 화면 글·스크롤백, 창 크기·자리(kitty `--os-window-geometry`), 칸 확대 상태, `--match`·`--relocatable`·`--base-dir`·`--save-only`.
- **줄바꿈 글자 막기:** 제목은 줄바꿈 글자(`\r`·`\v`·`\f`·U+2028 등 kitty와 같은 줄 경계)를 공백으로 바꾸고, 명령 인자는 줄바꿈이 있으면 `$'…'`로 써서 칸 제목이나 인자가 새 줄(`launch …`)을 끼워 넣지 못하게 합니다. `$`는 `$$`로 써서 읽을 때 풀리지 않습니다.
- **파일:** 권한 0600으로 같은 폴더에 임시 파일을 만들어 쓰고 `rename`으로 바꿉니다(쓰다 멈춰도 있던 파일이 반쯤 잘리지 않습니다). 있던 파일의 권한은 이어받지 않고, 심볼릭 링크를 따라가 쓰지 않고 링크 자리를 바꿉니다.
- **`goto_session:경로`:** `~`·`$변수`를 풀고 상대 경로는 설정 폴더 기준입니다(kitty `resolve_session_arg_path`). 세션 파일의 첫 창은 지금 창 끝에 탭으로 더하고(kitty `add_tabs_from_session`), `new_os_window` 뒤의 창은 새 창으로 엽니다. 읽기 규칙·상한·인자 배열은 시작할 때와 같습니다. 폴더·없는 파일·읽지 못한 파일은 알림으로 알립니다. 퀵 터미널에서는 쓰지 않습니다.
- **키 묶음·메뉴·팔레트에서만:** 세션 파일은 칸에서 돌릴 명령을 담으므로 두 동작은 사용자가 쓴 키 묶음·메뉴·팔레트에서만 부릅니다. 제어 소켓(`btctl`)에는 없고, AppleScript `perform action`과 OSC로는 열리지 않습니다(그 요청은 `false`로 답합니다).

### kitty와 다른 점

- 모르는 줄을 경고하고 넘어갑니다(kitty는 파일 전체를 버림).
- `launch --cwd`의 상대 경로는 세션 파일 폴더 기준입니다(kitty는 `os.path.abspath`라 kitty 프로세스의 작업 폴더 기준으로 읽었습니다. 이 차이는 코드를 읽어 안 것이고 실제 kitty로 재지 않았습니다).
- 표준 입력(`--session -`)은 받지 않습니다.
- `close_session`·`new_window_with_cwd`와 `{session_name}` 탭 제목 틀은 없습니다. `goto_session`은 경로를 꼭 줘야 하고(고르는 화면·이전 세션으로 가기 `-1`·`--sort-by`·`--active-only`는 없음), 이미 연 세션으로 돌아가지 않고 열 때마다 새로 엽니다. `save_as_session`은 위에 쓴 옵션 몇 개만 있습니다(`--use-foreground-process`·`--relocatable`·`--match`·`--base-dir`·`--save-only`·`--os-window-geometry`는 없고, 저장 뒤 편집기로 열지도 않습니다). 쓰는 글도 kitty와 달라 `set_layout_state`·`enabled_layouts`는 쓰지 않고 `layout splits`로 씁니다.
- 칸 안의 환경(`--env`)은 값이 있는 `이름=값`만 받고, `--env 이름`(kitty 환경에서 복사)은 경고합니다.

## kitty 색 프로토콜(OSC 21)

설정 키는 없고, 프로그램이 `OSC 21 ; 키=값 ; 키=값 … ST`(또는 BEL)로 터미널 색을 묻고 바꿉니다. `osc-color-report-format`과 상관없이 답합니다(Ghostty도 그 설정을 OSC 4·10·11에만 씁니다). 색 글은 Ghostty와 같게 `#`과 16진수 3·6·9·12자리, `#` 없는 16진수 3·6자리, `rgb:`·`rgbi:`, X11 색 이름(대소문자와 빈칸 무시)을 받습니다.

- 키: `foreground`, `background`, `cursor`, 팔레트 번호 `0`~`255`. Ghostty처럼 `selection_foreground`·`selection_background`·`cursor_text`·`visual_bell`·`second_transparent_background`도 받지만 들고 있는 색이 없어 설정·되돌리기는 무시하고, 질의에는 그 키를 빼고 답합니다(그 키만 물으면 `ESC ] 21`과 끝맺음만 갑니다).
- 값: `?`는 질의, 비면(`cursor=` 또는 `=` 없이 `cursor`) 되돌리기, 그 밖에는 색(`#rrggbb`, `rgb:r/g/b`, `rgbi:0.5/0.5/0.5`, X11 색 이름). 색이 틀리거나 키를 모르는 항목은 그 항목만 버립니다.
- 답은 한 번에 `ESC ] 21 ; foreground=rgb:rr/gg/bb ; …` 꼴이고 끝맺음은 요청을 따릅니다. 질의는 앞에서 바꾼 값을 봅니다(`background=#102030;background=?` → `102030`). 팔레트 키는 `02`로 물어도 `2`로 답합니다.
- 설정한 색은 OSC 4·10·11·12와 같은 자리에 남습니다. 설정을 다시 읽어도 남고, 초기화(RIS)와 소프트 리셋은 팔레트만 되돌립니다(전경·바탕·커서는 그대로).
- 요청 하나는 항목 526개(`(255+8)*2`)까지입니다. 넘으면 요청 전체를 버리고, 스캐너의 OSC 상한(8KiB)을 넘는 요청도 버립니다.

## btctl 명령

`btctl`은 제어 소켓으로 터미널을 조종합니다. 칸은 `--tab 칸번호`로 고르고(없으면 `BT_TAB_ID`, 탭 밖이면 고른 칸) 번호는 `btctl list`에 나옵니다. 모든 명령은 `btctl --help`에 있습니다.

| 명령 | 하는 일 |
|---|---|
| `ping` `list` `new` `focus` `quick` `reload-config` | 살아 있는지, 칸 목록(`--json`이면 `status`·`status_text`·`status_progress`·`last_exit_code`·`group`·`group_collapsed`도: 칸의 프로그램 상태, 마지막 명령의 종료 코드, 든 탭 묶음의 이름과 접힘. 값이 없으면 필드가 없습니다), 새 탭·칸·창, 칸으로 가기, 퀵 터미널, 설정 다시 읽기 |
| `send` `run` `last` | 글 넣기, 명령 돌리고 결과 받기, 마지막 명령 결과(읽기 전용 칸은 `send`·`run` 거절) |
| `read` `wait` `notify` | 화면 읽기, 글이 나올 때까지 기다리기, 알림 달기 |
| `close` `close-tab` | 칸 / 칸이 든 탭(나뉜 칸 모두)을 확인 없이 닫기(AppleScript `close`·`close tab`과 같음) |
| `set-title` `set-tab-title` | 칸 / 탭 제목 덮어쓰기. 글이 없으면 지움. 제어 문자는 지우고 200자로 자름 |
| `send-key [--mods shift,control,option,command] 키` | 키 이름(`enter`·`a`·`arrowUp`, AppleScript `send key`와 같은 이름)으로 키 보내기. 사람이 누른 키와 같은 인코더·키 묶음을 지남. 읽기 전용 칸과 확인·검색·팔레트·제목 막대가 열린 창에는 거절 |
| `send --key 키 [--mods ...]` | `send-key`와 같은 일(같은 요청, 같은 길). 글이 아니라 키 이름을 보낼 때 |
| `watch` | 이벤트를 한 줄 JSON씩 계속 찍습니다(b-studio 같은 도구가 `list`를 계속 묻지 않고 알게). 이벤트: `{"event":"status","tab":2,"state":"blocked","progress":40,"text":"제목"}`(칸의 프로그램 상태 OSC 7501이 바뀜, 기록이 없어지면 `"state":"none"`), `{"event":"command_finished","tab":2,"exit_code":1,"duration_ms":5300}`(셸 통합), `{"event":"notification","tab":2,"title":"..."}`(앱이 데스크톱 알림을 띄움, 제목만), `{"event":"tab_opened","tab":3}`·`{"event":"tab_closed","tab":3}`, 조용할 때 15초마다 `{"event":"ping"}`. 화면 글·명령 글·출력·알림 본문은 싣지 않고, 글은 제어 문자를 지워 120자로 자릅니다. 구독은 동시에 8명까지이고, 큐(256줄)가 차면 그 구독자는 이벤트를 건너뛰고 큐를 다 받은 뒤 `{"event":"lagged"}`를 받습니다(받으면 `btctl list`로 지금 상태를 다시 읽습니다). 5초 안에 받아 가지 못하는 손님은 앱이 연결을 끊습니다. 지난 일은 다시 보내지 않습니다. 끝내려면 Ctrl-C |
| `get-text [--extent screen\|all\|selection\|last-output]` | 글 읽기(읽기 전용). `all`은 스크롤백 포함, `selection`은 고른 글, `last-output`은 마지막 명령 출력(셸 통합 필요) |
| `scroll up\|down [줄]\|page-up\|page-down\|top\|bottom` | 스크롤백 움직이기 |
| `resize [--amount 점] left\|right\|up\|down` | 나뉜 칸의 경계 밀기(키 묶음 `resize_split`과 같음, 기본 20점) |

## 셸 통합

탭에서 띄우는 zsh·bash·fish·nushell에 셸 통합을 자동으로 싣습니다(Ghostty와 같은 방식, 사용자 설정은 그대로 읽힘. [assets/shell-integration](../assets/shell-integration/README.md)). 셸이 명령의 시작·끝·종료 코드(OSC 133)와 명령 글(OSC 633;E)을 알려 주면 터미널이 이렇게 씁니다.

- Cmd-↑ / Cmd-↓: 앞·뒤 프롬프트로 스크롤
- 프롬프트에서 화면 지우기(`clear`·Ctrl-L이 보내는 `CSI 2 J`): 지우기 전에 화면을 스크롤백으로 올립니다(Ghostty와 같음). 마지막 글 줄이 프롬프트(OSC 133;A·P)일 때만이고, 명령 출력이 아래에 있거나 셸 통합이 없으면 스크롤백에 쌓지 않고 지웁니다
- 창 크기를 바꿀 때: 커서가 프롬프트에 있으면 프롬프트 줄을 비워 셸이 다시 그리게 합니다. 셸이 `OSC 133;A;redraw=0`을 보내면 하지 않고, `redraw=last`는 커서 줄만 비웁니다. 싣는 bash 스크립트는 `redraw=last`를 보내고 zsh는 기본값(전부 다시 그림)을 씁니다
- OSC 133의 `L`(fresh-line), `N`, `P`, `I`와 `k=`(프롬프트 종류)·`aid=`도 읽습니다. `click_events=`·`cl=`은 프롬프트 클릭 이동(`cursor-click-to-move`, ADR-033)이 씁니다
- 기본은 창을 보지 않을 때 10초(`notify-command-seconds`) 넘게 걸린 명령이 끝나면 데스크톱 알림. 실패하면 "명령이 실패했습니다". `notify-on-command-finish`를 적으면 Ghostty처럼 그 키들(`-action`, `-after`)을 따릅니다
- `btctl run -- <명령>`: 그 탭에서 명령을 돌리고 끝날 때까지 기다려 출력을 찍고 그 종료 코드로 끝납니다. 에이전트가 다른 탭을 도구로 쓰는 길입니다. `btctl last`는 마지막으로 끝난 명령

셸마다 싣는 방법과 하는 일이 다릅니다. 끄려면 `shell-integration = none`.

- zsh: `ZDOTDIR`을 바꿔 싣습니다. 다른 훅이 PS1을 다시 만들어 표지가 빠진 프롬프트에는 줄 편집기가 시작할 때(`zle-line-init`) `133;B`를 보강합니다(사용자의 `zle-line-init`은 그대로 부름)
- bash: `--rcfile`로 싣습니다
- fish: 환경 변수 `XDG_DATA_DIRS` 맨 앞에 폴더를 더해 싣습니다(`config.fish`는 그대로). 명령 경계(A·C·D)·명령 글·폴더(OSC 7)와 `cursor`·`path`를 합니다. `title`은 fish가 제목을 직접 정합니다
- nushell: 같은 방식으로 싣습니다. 명령 경계·폴더는 nushell이 `$env.config.shell_integration`으로 직접 보내므로(기본 켬) 여기서는 `cursor`·`path`만 합니다
- elvish: `XDG_DATA_DIRS`로 모듈만 보이게 하고, 켜려면 `rc.elv`에 `if (has-env BT_SHELL_INTEGRATION_DIR) { try { use kkaebi-integration } catch { } }`를 적습니다(Ghostty와 같음, Kkaebi가 `rc.elv`를 고치지 않습니다). `133;B`(입력 시작)는 못 보냅니다
- 설정 `env`로 `XDG_DATA_DIRS`를 정하면 그 값이 이겨 fish·nushell·elvish 통합이 꺼집니다
- 셸이 폴더를 알리는 OSC 7은 폴더 이름의 제어 문자를 지워 보냅니다(이름이 OSC를 끊지 못하게)

### 셸 통합 기능

`shell-integration-features`로 기능마다 켜고 끕니다(Ghostty와 같은 이름·기본·문법). 켜진 이름은 환경 변수 `BT_SHELL_FEATURES`(쉼표로 이은 글)로 셸 스크립트에 가고, 스크립트는 이름이 정확히 맞는지만 비교합니다(값을 eval하지 않습니다). 셸 통합이 없는 탭(`shell-integration = none`, 다른 셸, `command`를 준 탭)에서는 어느 기능도 일하지 않습니다.

| 기능 | 기본 | 하는 일 |
|---|---|---|
| `cursor` | 켬 | 프롬프트에서 커서를 깜박이는 막대(`CSI 5 SP q`)로, 명령이 도는 동안은 원래 모양(`CSI 0 SP q`, `cursor-style`)으로. 끄면 `cursor-style`이 그대로 보입니다 |
| `title` | 켬 | 프롬프트에서는 창 제목을 지금 폴더(`~` 줄임, 길면 `…/뒤 세 마디`)로, 명령이 도는 동안은 그 명령 글(200자까지)로 정합니다. 제어 문자는 공백으로 바꿉니다. 설정 `title`로 제목을 고정했으면 그 값이 먼저입니다 |
| `path` | 켬 | Kkaebi 실행 파일이 있는 폴더(`btctl`이 함께 있을 때만)를 첫 프롬프트에서 PATH **끝**에 한 번 더합니다. 이미 있으면 더하지 않습니다. 앱 묶음 밖에서 `btctl`을 바로 부르게 하려는 것입니다. Ghostty의 `path`와 같은 뜻입니다 |
| `sudo` | 끔 | 받기만 합니다. Ghostty에서는 `sudo`가 terminfo(`TERMINFO`)를 지키게 감싸는 기능인데, Kkaebi는 `TERM=xterm-256color`라 지킬 terminfo가 없어 하는 일이 없습니다 |
| `ssh-env` | 끔 | 받기만 합니다. Ghostty 1.4.0에서는 `ssh`를 `ghostty +ssh`로 감싸 `COLORTERM`·`TERM_PROGRAM`·`TERM_PROGRAM_VERSION` 셋을 `-o SendEnv=…`로 원격에 보내는 기능입니다(`src/cli/ssh.zig`. 원격 sshd가 `AcceptEnv`로 받아야 닿습니다). Kkaebi는 `ssh`를 감싸지 않으므로(원격으로 가는 길을 만들지 않습니다) 이 셋은 로컬 셸에만 있고 ssh 너머로는 가지 않습니다. 원격에서 `COLORTERM`을 쓰려면 직접 맞춥니다: 로컬 `~/.ssh/config`에 `Host *` 아래 `SendEnv COLORTERM TERM_PROGRAM TERM_PROGRAM_VERSION`, 원격 `sshd_config`에 `AcceptEnv COLORTERM TERM_PROGRAM TERM_PROGRAM_VERSION`(원격 서버 설정이 필요하고, 이 안내는 Ghostty 소스에서 읽은 것이며 Kkaebi에서 ssh로 돌려 보지 않았습니다). `TERM`은 처음부터 `xterm-256color`라 바꿀 것이 없습니다 |
| `ssh-terminfo` | 끔 | 받기만 합니다. Kkaebi는 자기 terminfo가 없고, 원격 호스트에 무엇을 설치하는 동작은 하지 않습니다 |

`cursor`와 `title`은 zsh·bash 모두에서 `precmd`·`preexec`(bash는 `PROMPT_COMMAND`·DEBUG 덫) 훅으로 보냅니다. zsh의 `zle` 위젯(줄 편집 중 모양 바꾸기)은 쓰지 않아, 줄 편집 도중 프로그램이 모양을 바꾸면 다음 프롬프트까지 그대로입니다.

## 시험용 환경 변수

설정 파일의 키가 아니라 환경 변수입니다. 실험을 위한 것이라 이름과 동작이 예고 없이 바뀔 수 있습니다.

| 변수 | 뜻 |
|---|---|
| `BT_GPU=0`·`BT_GPU=1` | 창을 그리는 길을 고릅니다. macOS는 GPU(wgpu, Metal)가 기본이고 `BT_GPU=0`이면 CPU로 그립니다. 다른 OS는 CPU가 기본이고 `BT_GPU=1`이면 GPU로 그립니다(macOS 밖에서는 재지 않았습니다). 다른 값은 기본을 따릅니다. GPU 길은 CPU가 격자 밖의 것(창 바탕·탭 막대·칸 바탕, 그리고 kitty 그림·흐림·막대·팔레트 등 격자 위의 것)을 두 층으로 그리고 GPU가 층과 칸마다의 격자를 합칩니다. 합자, 투명 창(`background-opacity`)과 `background-image`도 GPU로 그립니다. GPU 어댑터·창 surface를 열지 못하거나, `window-colorspace = srgb`인데 레이어에 sRGB를 달지 못하고 surface도 Display P3를 주지 않거나, 투명 창인데 surface가 곱한 알파 모드를 주지 않으면 로그에 `GPU 길을 쓰지 못해 CPU 길로 그린다: <이유>`를 남기고 CPU로 그립니다. 창을 열 때 정하므로 설정을 다시 읽어도 열려 있는 창의 길은 바뀌지 않습니다(투명하지 않게 연 창은 나중에 투명도를 올려도 불투명으로 그립니다). 창을 만들 때 `그리기 길: GPU`·`CPU`와 첫 프레임까지 걸린 시간을 info 로그에 남깁니다. `RUST_LOG=debug` 로그에는 프레임마다 시간과, GPU 길이면 미룬 프레임·가려짐 건너뜀·층 견주기 건너뜀 누적 수가 붙습니다. 앱 묶음을 `open`으로 띄우면 환경 변수가 넘어가지 않으므로 `BT_GPU=0 <묶음>/Contents/MacOS/kkaebi`처럼 띄웁니다 |
| `BT_FRAME_LATENCY=1`~`3` | GPU 길의 프레임 지연(`desired_maximum_frame_latency`)을 고릅니다. Metal은 그림판을 지연 + 1장 돌려 쓰므로 창마다 2~4장입니다. 프레임 간격 짐작(미루기)의 줄 깊이도 같은 값입니다. 그 밖의 값이나 없으면 기본 1(그림판 2장)입니다. 예전 값 2(그림판 3장)는 `BT_FRAME_LATENCY=2`로 고릅니다. 창을 만들 때 info 로그에 `프레임 지연 N(그림판 M장)`을 남깁니다. 재 보려고 둔 것입니다 |

## 키 입력 → 화면 지연 재기

`RUST_LOG=b_terminal=debug`(또는 `RUST_LOG=debug`)로 띄우면, 칸에 사람 입력을 쓴 때부터 그 뒤 첫 PTY 출력이 든 프레임이 실제로 올라간 때까지를 한 줄로 남깁니다. debug 로그가 꺼져 있으면(기본 info) 칸은 시각도 적지 않습니다.

```
입력 → 화면: 12.3ms (칸 2, 출력 받음까지 3.1ms, 그리기 시작까지 4.0ms, GPU)
```

- 앞의 숫자는 입력 시각부터 올라간 때까지(OS 키 이벤트가 앱에 오기 전과 화면 패널의 표시 지연은 들어 있지 않습니다), `칸 N`은 칸 번호입니다.
- `출력 받음까지`는 입력 시각부터 PTY 출력이 처음 읽힌 때까지입니다. 프로그램(셸)이 메아리를 만드는 몫이라 앱의 몫이 아닙니다. 앱 몫은 앞의 숫자에서 이것을 뺀 값에 가깝습니다.
- `그리기 시작까지`는 입력 시각부터 그 출력을 담은 화면을 뜬 때까지입니다. 끝의 `GPU`·`CPU`는 올린 길입니다.
- 입력 시각을 적는 자리는 키 입력(인코딩한 바이트), IME 확정 글자, 붙여넣기, `text:` 동작, `btctl send`입니다(마우스 보고·초점 보고·`btctl run`은 아닙니다). 이미 적혀 있으면 덮지 않아 가장 이른 것이 남습니다.
- 출력이 오지 않으면(메아리 없는 입력) 찍지 않습니다. 시각이 1초를 넘게 낡으면 버리고 찍지 않으며, 그 뒤 첫 입력이 새로 적습니다. 1초는 오래 걸리는 명령의 결과나 메아리 없는 입력 뒤의 엉뚱한 출력을 지연으로 잘못 재지 않으려고 고른 값이고, 더 좋은 근거로 정한 것은 아닙니다.
- 가려진 창이나 건너뛴 프레임(올리기가 `Presented`가 아닌 것)에서는 찍지 않습니다. 그 출력은 다음에 올라가는 프레임에서 잽니다. CPU 길은 바뀐 것이 없어 올리지 않은 프레임에서도 찍지 않습니다.
- 출력이 중간에 한 번 더 오는 프로그램은 첫 출력 기준이라, 마지막 출력이 올라간 때가 아니라 첫 출력이 든 프레임이 올라간 때를 잽니다.

잴 때는 셸의 줄 편집기가 섞이지 않게 `/bin/cat` 같은 단순한 프로그램이 도는 칸에 `btctl send`로 글을 보냅니다.

```sh
RUST_LOG=kkaebi=debug HOME=<빈 폴더> TMPDIR=/tmp/bt ./target/release/kkaebi 2> latency.log &
# 칸에서 /bin/cat을 띄운 뒤
for i in $(seq 20); do btctl send "x"; sleep 0.3; done
grep -c '입력 → 화면:' latency.log
grep '입력 → 화면:' latency.log | sed -E 's/.*화면: ([0-9.]+)ms.*/\1/' | sort -n
```
