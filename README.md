# b-terminal

<img src="docs/images/icon.png" width="96" alt="b-terminal 아이콘: 어두운 둥근 사각형 위 초록 프롬프트 기호와 밑줄 커서, 왼쪽 위 파란 b">

> Ghostty 같은 순수 Rust 터미널. Ghostty와 같은 설정 문법과 키를 쓰되 Ghostty 없이 혼자 서고, 한글 입력을 고쳐 씁니다. Claude Code·Codex 같은 AI CLI가 쓰는 신호(Shift+Enter, 알림, 진행 표시, 클립보드, 셸 통합, 프로그램 상태)도 빠짐없이 받고, 스크립트가 터미널을 조종하는 `btctl`과 Ghostty와 같은 AppleScript 사전이 있습니다.

아직 만드는 중입니다. 처음 보신다면 [docs/overview.md](docs/overview.md)부터 읽으세요. 계획과 진행은 [ROADMAP.md](ROADMAP.md)에 있습니다.

<img src="docs/images/window-demo.png" width="760" alt="b-terminal 창. 위쪽 탭 줄에 탭 셋이 있고 가운데 cargo build 탭 아래에 일하는 중을 알리는 파란 막대가 있다. 왼쪽 칸에는 한글 문장, 16색·256색·24비트 색, 굵게·기울임·밑줄·물결 밑줄·겹밑줄·반전·취소선 글자, 둥근 상자 선과 막대, 색 이모지와 링크가 있고, 오른쪽으로 나눈 칸에는 cargo test 출력이 있다">

- 터미널이 할 일에 집중합니다: PTY, VT 해석, 렌더링, 탭, 한글 IME, 복사·붙여넣기, 설정, 그리고 AI CLI가 쓰는 표준 신호([조사 기록](docs/research/2026-11-06-agentic-terminal.md)).
- AI 에이전트를 다루는 화면(에이전트 목록·상태·사용량)은 [b-studio](https://github.com/dj258255/b-studio)의 일입니다. b-studio는 b-terminal 안에서 도는 프로그램 중 하나입니다(herdr가 Ghostty 안에서 돌듯이). 경계는 [ADR-005](docs/decisions.md#adr-005-b-terminal은-순수-터미널이고-ai-작업-화면은-b-studio가-맡는다)에 적었습니다.

## 설치와 띄우기

macOS 앱으로 묶어 씁니다(Rust 1.87 이상, Xcode 명령줄 도구).

```bash
scripts/bundle-macos.sh --install   # ~/Applications/b-terminal.app (btctl도 앱 안에)
open ~/Applications/b-terminal.app
```

Finder에서 폴더(나 파일)를 오른쪽 눌러 "서비스" → "New b-terminal Tab Here" 또는 "New b-terminal Window Here"를 고르면 그 폴더에서 새 탭·창이 뜹니다(파일이면 그 부모 폴더. 실행하지는 않습니다). 앱 묶음을 `~/Applications`나 `/Applications`에 두면 macOS가 서비스를 찾습니다. 메뉴에 안 보이면 시스템 설정 → 키보드 → 키보드 단축키 → 서비스에서 "파일 및 폴더" 아래 항목을 켜거나 로그아웃·로그인을 해 보세요.

다른 Mac에 나눠 주려면 Developer ID 서명과 공증이 필요합니다: [docs/release-macos.md](docs/release-macos.md).

개발 중에는 `cargo run --release -p bt-app`(인자: `-e <프로그램>`, `--cwd <폴더>`, `--config-file`, `--show-config`, `--list-themes`)로 띄웁니다. 메뉴 막대의 "설정…"이 `~/.config/b-terminal/config`를 예시와 함께 만들어 엽니다.

| 키(macOS 기본) | 하는 일 |
|---|---|
| Cmd-C / Cmd-V | 시스템 클립보드로 복사 / 붙여넣기(괄호 붙여넣기 모드면 감싸서) |
| Cmd-Shift-V(편집 메뉴 "선택 붙여넣기") | 고른 글 붙여넣기. 글을 고르기만 하면 앱 안 선택 클립보드에 담기고(`copy-on-select = primary`, 기본) Cmd-V의 시스템 클립보드는 그대로입니다. 고르면 시스템 클립보드로 복사하려면 `copy-on-select = clipboard` |
| Cmd-= / Cmd-- / Cmd-0 | 고른 칸의 글자 크기(Ghostty처럼 칸마다 따로) |
| Cmd-N / Cmd-T / Cmd-W / Cmd-Opt-W | 새 창 / 새 탭 / 칸 닫기(칸이 하나면 탭) / 탭 닫기 |
| Cmd-1~8, Cmd-9, Cmd-Shift-[ / Cmd-Shift-] | 탭 옮기기(탭 줄을 눌러도 됩니다. 탭 줄에서 가운데 클릭은 탭 닫기, 두 번 누르기는 탭 제목 바꾸기, 누른 채 끌면 탭 순서 바꾸기) |
| Cmd-D / Cmd-Shift-D | 화면을 오른쪽 / 아래로 나누기 |
| Cmd-[ / Cmd-], Cmd-Opt-방향키 | 앞·다음 칸, 그쪽 칸으로(칸을 눌러도 됩니다. 고르지 않은 칸을 누르면 그 칸만 고르고 누름은 프로그램에 보내지 않습니다) |
| Cmd-Ctrl-방향키 / Cmd-Ctrl-= / Cmd-Shift-Enter | 경계 밀기 / 칸 크기 고르게 / 칸 크게 보기 |
| 칸 사이 경계선을 끌기 / 두 번 누르기 | 그 경계선의 비율 바꾸기(칸마다 최소 10pt) / 칸 크기 고르게. 경계선 위에서 포인터가 크기 조절 모양이 됩니다 |
| Shift-PageUp / PageDown | 스크롤백 |
| Cmd-↑ / Cmd-↓ | 앞·뒤 프롬프트로(셸 통합) |
| Shift-Enter | Claude Code 등에서 줄바꿈(kitty 키보드 프로토콜. 프로그램이 켰을 때) |
| Cmd-F, Enter / Shift-Enter, Esc | 스크롤백에서 찾기, 위 / 아래 맞은 곳, 닫기(Cmd-G / Cmd-Shift-G도 됨) |
| Cmd-Shift-P | 명령 팔레트(동작을 이름으로 찾아 부름, ↑↓ Enter, Esc) |
| Cmd-K | 화면 지우기 |
| Cmd-Shift-, | 설정 다시 읽기 |
| (전역, 직접 묶음) | 퀵 터미널: `keybind = global:ctrl+backquote=toggle_quick_terminal`이면 어느 앱에서든 Ctrl-` 로 화면 가장자리에서 미끄러져 나오는 창을 보였다 숨김(`quick-terminal-position` 등) |
| (직접 묶음) | 패널: `keybind = ctrl+alt+p=toggle_panel`이면 `panel-edge`·`panel-lines`·`panel-command` 설정대로 화면 가장자리에 붙는 터미널 창을 띄우고, 다시 누르면 숨깁니다(퀵 터미널과 달리 포커스를 잃어도 남음) |
| Cmd-클릭 | 링크 열기(Cmd를 누르면 URL·OSC 8 링크에 밑줄과 실제 주소가 보입니다. 이미 밑줄 친 글은 이중 밑줄) |
| 마우스 끌기, 두 번·세 번 누르기 | 글자·단어·줄 고르기(앱이 마우스를 쓰면 Shift를 누른 채로). 고른 글은 선택 클립보드에 담깁니다 |
| Option을 누른 채 끌기(Linux는 Ctrl+Alt) | 사각 고르기(누르는 동안 포인터가 십자) |

모든 키는 설정의 `keybind`로 바꿀 수 있습니다([docs/configuration.md](docs/configuration.md#키-묶음)).

## 설정

`~/.config/b-terminal/config`에 Ghostty와 같은 문법으로 씁니다. 글꼴(JetBrains Mono, Nerd Font 기호)과 테마 913개를 앱에 넣어 두어 Ghostty를 깔지 않아도 됩니다(`b-terminal --list-themes`). Ghostty 설정을 옮겨 오려면 `import-ghostty = true`.

```
theme = Dracula
font-family = D2Coding
font-size = 15
cursor-style = bar
window-padding-x = 12
```

<img src="docs/images/config-dracula-d2coding.png" width="760" alt="위 설정으로 띄운 b-terminal. Dracula 색, D2Coding 글꼴로 한글이 두 칸에 꼭 맞게 놓이고, 맨 아래 줄에 막대 커서가 있다">

지원하는 키와 읽는 순서는 [docs/configuration.md](docs/configuration.md)에 있습니다. `b-terminal --show-config`가 지금 적용된 값을 보입니다.

### 프롬프트 꾸미기

- 프롬프트는 셸이 그립니다. b-terminal에는 프롬프트 테마를 넣지 않았습니다(Ghostty·kitty도 같음).
- Nerd Font 기호가 앱에 들어 있습니다. 아이콘을 쓰려고 글꼴을 따로 깔 필요가 없습니다.
- zsh + [Powerlevel10k](https://github.com/romkatv/powerlevel10k):

```sh
brew install powerlevel10k
echo 'source "$(brew --prefix)/share/powerlevel10k/powerlevel10k.zsh-theme"' >> ~/.zshrc
exec zsh   # 처음 띄우면 모양을 묻습니다. 다시 고르려면 p10k configure
```

<img src="docs/images/prompt-p10k.png" width="760" alt="b-terminal에서 띄운 Powerlevel10k 프롬프트. 왼쪽에 사과·폴더·git 아이콘과 ~/my-project, main 브랜치, 오른쪽 끝에 시각과 시계 아이콘이 있고 한글과 16색 팔레트가 보인다">

- 테마는 바탕색과 기본 16색만 바꿉니다. 아래는 기본·Catppuccin Mocha·TokyoNight·Dracula.
- Powerlevel10k 기본 설정은 256색 번호를 직접 써서, 테마를 바꿔도 프롬프트 색은 그대로입니다. 테마를 따라가게 하려면 `p10k configure`에서 "8 colors".

<img src="docs/images/prompt-themes.png" width="760" alt="같은 Powerlevel10k 화면을 네 테마로 띄워 2×2로 모은 그림. 바탕과 팔레트는 테마마다 다르고 프롬프트 색은 같다">

- bash·zsh·fish 공용인 [Starship](https://starship.rs)은 `brew install starship` 뒤 `~/.zshrc`에 `eval "$(starship init zsh)"` 한 줄.

### 함께 쓰는 도구

- 도구마다 따로 맞춘 것은 없습니다. 표준 기능(Nerd Font 아이콘, 트루컬러, kitty 그래픽·키보드, 마우스, 괄호 붙여넣기)으로 돕니다.
- 아래는 격리한 시험 앱(0.126.0, macOS 26.3.1)에서 한 번씩 띄워 본 결과입니다.

| 도구 | 판 | 본 것 |
|---|---|---|
| [starship](https://starship.rs) | 1.27.0 | 브랜치 아이콘, 📦·🦀 이모지, 오래 걸린 명령의 `took 2s` |
| [fzf](https://github.com/junegunn/fzf) | 0.75.0 | `--height 12 --border` 테두리 창, `77`로 거르고 Enter → `77` 출력 |
| [lazygit](https://github.com/jesseduffield/lazygit) | 0.66.3 | 상태·파일·diff 창, `q`로 끄면 셸 프롬프트로 돌아옴 |
| [btop](https://github.com/aristocratos/btop) | 1.4.8 | CPU 점자 그래프와 색, `q`로 끄면 셸 프롬프트로 돌아옴 |
| [yazi](https://github.com/sxyazi/yazi) | 26.9.1 | 파일 아이콘, 그림 미리보기(kitty 그래픽의 유니코드 자리표시) |

<img src="docs/images/tools-yazi-fzf.png" width="760" alt="왼쪽은 yazi. 파일 목록에서 icon.png를 고르자 오른쪽 칸에 b-terminal 앱 아이콘 그림이 그려졌다. 오른쪽은 starship 프롬프트에서 seq 1 100을 fzf로 넘겨 77로 거른 화면">

## 원격 조종(btctl)

kitty·WezTerm의 원격 조종처럼, 스크립트가 터미널의 탭을 열고 글을 넣고 화면을 읽을 수 있습니다. 탭 안의 셸에는 `BT_SOCKET`(제어 소켓)과 `BT_TAB_ID`(그 탭 번호)가 들어 있습니다. 화면을 나누면 칸마다 번호가 따로 있습니다.

```bash
# 앱 안의 btctl: ~/Applications/b-terminal.app/Contents/MacOS/btctl (또는 cargo install --path crates/bt-ctl)
btctl list                               # 탭 목록
btctl new --cwd ~/dev -- htop            # 새 탭에서 htop
btctl new --split right -- tail -f log   # 이 칸을 나눠 오른쪽에서 tail
btctl new --window                       # 새 창
btctl quick                              # 퀵 터미널 보이기·숨기기
btctl send --tab 2 --enter "make test"   # 2번 탭에 글과 Enter
btctl read --tab 2                       # 2번 탭 화면을 글로
btctl read --tab 2 --lines 2000          # 스크롤백까지 2000줄
btctl wait --tab 2 --timeout 30 -- 준비됨  # 그 글이 나올 때까지 기다림
btctl notify "빌드" "끝났습니다"           # 이 탭에 알림
btctl reload-config                      # 설정 다시 읽기
btctl run --tab 2 -- cargo test          # 2번 탭에서 돌리고 끝날 때까지 기다려 출력·종료 코드(셸 통합)
btctl last --tab 2 --json                # 2번 탭에서 마지막으로 끝난 명령
btctl send --tab 2 --key enter            # 키 이름으로 키 보내기
btctl watch                              # 상태 바뀜·명령 끝·알림·탭 열림/닫힘을 한 줄 JSON으로 계속 받기
```

제어 소켓은 같은 사용자만 닿는 폴더(0700)의 소켓(0600)입니다. 자세한 경계는 [SECURITY.md](SECURITY.md)에 있습니다.

## AppleScript

macOS 앱 묶음에는 Ghostty 1.4와 같은 AppleScript 사전이 있습니다. 창·탭·터미널 객체를 읽고, 새 창·탭·분할을 만들고, 글·키·마우스를 보내고, 키 묶음과 같은 동작을 부릅니다. Ghostty용으로 쓴 스크립트를 앱 이름만 바꿔 돌릴 수 있습니다.

```applescript
tell application "b-terminal"
    set t to focused terminal of selected tab of front window
    input text "make test" to t
    send key "enter" to t
    set r to split t direction right
    perform action "goto_tab:1" on r
    new tab in front window with configuration {initial working directory:"/tmp", command:"htop"}
end tell
```

macOS는 스크립트를 보내는 앱마다 처음에 자동화 허락을 묻습니다. 끄려면 `macos-applescript = false`. 명령과 경계(읽기 전용 칸, 붙여넣기 보호, 크기 상한)는 [docs/configuration.md](docs/configuration.md)의 `macos-applescript`에 있습니다.

## AI 코딩 에이전트 CLI와 쓰기

Claude Code·Codex·Gemini CLI 같은 에이전트 CLI는 보통 터미널 프로그램이라 그대로 돕니다. b-terminal이 이런 프로그램에 주는 것은 다음과 같습니다.

- 깜빡임 없는 다시 그리기(동기화 출력, 모드 2026), Shift+Enter 줄바꿈(kitty 키보드 프로토콜), 밝은·어두운 테마 따라가기(모드 2031·OSC 11), 괄호 붙여넣기
- 상태 표시(OSC 7501, Program Status Protocol): 프로그램이 "일하는 중·사용자를 기다림·끝남·실패"를 알리면 탭에 표시합니다. 보고 있지 않은 탭이 기다리거나 끝나면 데스크톱 알림도 냅니다. Claude Code 2.1.295 이상은 설정 없이 보냅니다(tmux 안에서는 보내지 않습니다)

Claude Code는 자기가 아는 터미널(iTerm2·kitty·Ghostty)에서만 스스로 데스크톱 알림을 보내고 링크를 씁니다(2.1.327에서 확인). b-terminal은 그 신호(OSC 777·99·8)를 모두 받으므로, 필요하면 직접 켭니다.

```bash
# Claude Code 자신의 알림을 OSC 777로(~/.claude/settings.json). OSC 7501 알림과 겹칠 수 있습니다
#   { "preferredNotifChannel": "ghostty" }
export FORCE_HYPERLINK=1   # 파일·주소를 OSC 8 링크로 씁니다(Cmd+클릭으로 엶)
```

Codex CLI는 터미널 이름을 보지 않고 OSC 7501을 보내므로 탭 상태는 설정 없이 뜹니다. Codex 자신의 알림은 기본값(`auto`)에서 아는 터미널(Ghostty·iTerm2·kitty·Warp·WezTerm)에만 OSC 9로 가고 b-terminal에는 벨(BEL)로 옵니다. 벨은 `bell-features`를 따라 Dock 아이콘을 튀기고 탭 제목에 🔔를 붙입니다. 알림 글까지 받으려면 직접 켭니다(openai/codex main 코드에서 확인, 2026-11-18).

```toml
# ~/.codex/config.toml. OSC 7501 알림과 겹칠 수 있습니다
[tui]
notification_method = "osc9"
```

Codex 0.168.0부터는 `notification_method = "osc777"`도 됩니다(b-terminal은 OSC 9와 OSC 777을 모두 받습니다. Codex 릴리스 노트로 확인했고 실제 Codex로는 재지 않았습니다, 2026-11-19).

Codex는 터미널을 보고 있지 않을 때만 알립니다(포커스 보고, 모드 1004). 앱 묶음으로 돌면 b-terminal이 낸 알림을 눌러 그 탭·칸으로 바로 갑니다(그 밖에는 스크립트 편집기가 열립니다, [troubleshooting 23번](docs/troubleshooting.md#23-데스크톱-알림을-누르면-b-terminal이-아니라-스크립트-편집기가-열린다)).

### 터미널 이름을 보고 기능을 켜는 프로그램

b-terminal은 kitty 그림 프로토콜을 받지만(`TERM_PROGRAM=b-terminal`, XTVERSION 답은 `b-terminal <버전>`), 몇몇 프로그램은 터미널 이름이 아는 이름과 같을 때만 그림 같은 기능을 씁니다. 아래는 각 프로그램의 소스와 이슈 본문을 2026-11-26에 읽은 것입니다. **b-terminal에서 실행해 보지는 않았고 소스에서 읽었습니다.** 이름을 맞추려고 b-terminal을 다른 터미널로 속이지는 않습니다. 필요하면 프로그램 쪽 우회를 직접 켭니다.

| 프로그램 | 읽은 것 | 우회 |
| --- | --- | --- |
| Claude Code | 그림은 질의에 답이 오고 XTVERSION 이름이 `kitty`·`ghostty`일 때만(anthropics/claude-code 이슈 #101306 본문이 2.1.296의 코드를 인용) | `CLAUDE_CODE_FORCE_TERMINAL_IMAGES=1`(같은 이슈 본문이 우회로 적음) |
| Codex CLI(pets) | `codex-rs/tui/src/terminal_capabilities/images.rs`가 알아본 터미널 이름이나 `TERM`·`TERM_PROGRAM`에 `kitty`·`ghostty`·`wezterm`이 들어 있을 때, 또는 환경 변수 `KITTY_WINDOW_ID`·`WEZTERM_EXECUTABLE`·`WEZTERM_VERSION`이 있을 때 kitty 그림을 씀. tmux·Zellij 안에서는 끔 | 같은 파일이 보는 환경 변수를 직접 설정하는 길뿐입니다(해 보지 않았고, b-terminal을 다른 터미널로 알리는 일이라 권하지 않습니다) |
| snacks.nvim | `lua/snacks/image/terminal.lua`가 터미널 이름에서 kitty·ghostty·wezterm을 찾고, 환경 변수 `SNACKS_KITTY`·`SNACKS_GHOSTTY`·`SNACKS_WEZTERM`이 있으면 그 값(`0`·`false`가 아니면 켬)이 우선 | `SNACKS_GHOSTTY=1`처럼. 이 이름들은 유니코드 자리표시 그림을 쓰는 것으로 적혀 있습니다(b-terminal이 그 방식을 받는지는 이 문서에서 확인하지 못했습니다) |
| tmux | master(2026-11-25)의 `tty-keys.c`가 XTVERSION 답을 `kitty(`·`ghostty `·`WezTerm `·`foot(` 같은 앞부분으로 가려 기능 묶음을 켬(1793~1800줄, `tty-features.c`의 표). `b-terminal`은 이 목록에 없습니다. 그림이 되는 빌드는 따로 kitty 질의(`a=q`, `i=31`)를 보내 `OK`가 오면 `kittygraphics`를 켬(질의는 `tty.c` 475줄, 답 읽기는 `tty-keys.c` 1611줄) | `terminal-features`(예: `set -as terminal-features ',b-terminal*:kittygraphics'`, 이 예는 `tmux.1`의 기능 이름 표와 옵션 설명에서 만든 것이고 실행해 보지 않았습니다) |
| Yazi | 이름을 모르면(`Brand::Unknown`) 환경 변수·XTVERSION 대신 kitty 질의(`a=q`)와 sixel 질의의 답으로 그림 방식을 정함(`yazi-emulator`, `yazi-adapter/src/drivers/drivers.rs`) | 필요 없음(소스로 읽은 것) |

Codex의 알림처럼 바깥 프로그램이 이름만 보는 경우가 더 있을 수 있습니다. 위 표에 없는 것은 확인하지 않았습니다. 이름이 맞지 않아 그림이 안 나오면 먼저 위 우회를 시험해 보세요.

b-terminal은 다른 터미널인 척하지 않습니다(`TERM_PROGRAM=b-terminal`). 에이전트 목록이나 상태 모아 보기 같은 작업 화면은 터미널이 아닌 별도 도구의 일로 둡니다.

## 문서

처음 보는 분

- [docs/overview.md](docs/overview.md): b-terminal 한눈에(무엇인가, Ghostty와 같은 점·다른 점, 구조, 보안 모델, 한계)
- [docs/configuration.md](docs/configuration.md): 설정 키와 기본값, 키 묶음
- [docs/troubleshooting.md](docs/troubleshooting.md): 겪은 증상과 해결
- [SECURITY.md](SECURITY.md): 보안 경계와 취약점 제보
- [먼저 볼 ADR](docs/decisions.md#먼저-볼-adr): 설계 결정 기록 중 먼저 읽을 것

개발 기록

- [ROADMAP.md](ROADMAP.md), [CHANGELOG.md](CHANGELOG.md): 판마다의 계획과 변경
- [docs/experiments/](docs/experiments/), [docs/research/](docs/research/): 실험 보고서와 조사 기록
- [CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md): 기여 방법과 코딩 에이전트(이 저장소를 고치는 도구)용 규칙

## 라이선스

MIT
