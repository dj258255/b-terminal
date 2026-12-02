# b-terminal 셸 통합(bash): OSC 133 명령 경계, OSC 633;E 명령 글, OSC 7 폴더.
# 기능별 켜고 끄기(설정 shell-integration-features)는 환경 변수 BT_SHELL_FEATURES(켜진 이름을 쉼표로 이은 글)로 온다.
# 그 값은 이름과 맞는지 비교만 한다(eval하지 않는다). 변수가 없으면 모두 꺼진 것으로 본다
[ -n "$_BT_INTEGRATED" ] && return
_BT_INTEGRATED=1
_bt_running=
_bt_at_prompt=
_bt_path_done=
_bt_f_cursor=
_bt_f_title=
_bt_f_path=
[[ ",${BT_SHELL_FEATURES}," == *",cursor,"* ]] && _bt_f_cursor=1
[[ ",${BT_SHELL_FEATURES}," == *",title,"* ]] && _bt_f_title=1
[[ ",${BT_SHELL_FEATURES}," == *",path,"* ]] && _bt_f_path=1

# 프롬프트 글 `$1`을 왼쪽부터 읽어, `$(...)`·백틱·`${...}` 밖에 있는 줄바꿈 뒤에만 표지 `$2`를 넣는다. 결과는 `_bt_marked`.
# bash는 프롬프트 이스케이프(`\n`, `\\`, `\033` …)를 먼저 풀고 그 결과에 치환을 하므로 두 단계를 함께 따라간다(#991, #1007):
# - `\\`는 글자 역슬래시가 되어 치환 단계에서 다음 글자를 막는다(`\\n`은 줄바꿈이 아니고 `\\$(`는 치환이 아니다)
# - 치환 안에서는 따옴표를 따라간다(따옴표 안의 괄호는 짝이 아니다). 치환 밖의 따옴표·괄호는 글자일 뿐이다
# - 8진 이스케이프가 구분자·따옴표·줄바꿈을 만들거나, 치환 안에 `case`나 짝 없는 `)`가 있으면 거기서 그만두고 나머지는 그대로 둔다
#   (모르면 넣지 않는다: 치환 안에 들어간 표지는 그 명령의 일부가 되어 프롬프트를 깬다)
_bt_mark_newlines() {
  local s="$1" m="$2" out= ctx= c d top o i=0 n=${#1} lit=0
  while (( i < n )); do
    c="${s:i:1}"; d="${s:i+1:1}"; top="${ctx:${#ctx}-1}"
    if [[ "$top" == "'" ]]; then
      [[ "$c" == "'" ]] && ctx="${ctx%?}"
      out+="$c"; i=$((i+1)); continue
    fi
    if [[ "$c" == '\' ]]; then
      case "$d" in
        '\') lit=$((1-lit)); out+="$c$d"; i=$((i+2)); continue ;;
        n) out+="$c$d"; i=$((i+2))
          [[ -z "$ctx" && $lit == 0 ]] && out+="$m"
          lit=0; continue ;;
        [0-7]) o="${s:i+1:3}"; o="${o%%[!0-7]*}"
          case $((8#$o)) in 10|34|36|39|40|41|92|96|123|125) break ;; esac
          out+="$c$o"; i=$((i+1+${#o})); lit=0; continue ;;
        D) o="${s:i}"
          [[ "$o" == '\D{'*'}'* ]] || break
          o="${o%%\}*}}"; out+="$o"; i=$((i+${#o})); lit=0; continue ;;
        *) out+="$c$d"; i=$((i+2)); lit=0; continue ;;
      esac
    fi
    if (( lit )); then out+="$c"; i=$((i+1)); lit=0; continue; fi
    case "$c$d" in
      '$('|'${') ctx+="$d"; out+="$c$d"; i=$((i+2)); continue ;;
    esac
    case "$c" in
      $'\n') out+="$c"; [[ -z "$ctx" ]] && out+="$m"; i=$((i+1)); continue ;;
      '`') if [[ "$top" == '`' ]]; then ctx="${ctx%?}"; else ctx+='`'; fi ;;
      *) if [[ -n "$ctx" ]]; then
          case "$c" in
            '"') if [[ "$top" == '"' ]]; then ctx="${ctx%?}"; else ctx+='"'; fi ;;
            "'") [[ "$top" == '"' ]] || ctx+="'" ;;
            '(') [[ "$top" == '"' ]] || ctx+='(' ;;
            ')') if [[ "$top" == '(' ]]; then ctx="${ctx%?}"; elif [[ "$top" != '"' ]]; then break; fi ;;
            '}') [[ "$top" == '{' ]] && ctx="${ctx%?}" ;;
            c) [[ "$top" != '"' && "${s:i:5}" == 'case ' ]] && break ;;
          esac
        fi ;;
    esac
    out+="$c"; i=$((i+1))
  done
  _bt_marked="$out${s:i}"
}
_bt_status() { _bt_ret=$?; }
_bt_precmd() {
  if [ -n "$_bt_running" ]; then
    printf '\e]133;D;%d\a' "$_bt_ret"
    _bt_running=
  fi
  # 프롬프트 표지(#338, Ghostty ghostty.bash 142~188줄). PS1에 `133;P;k=i`(줄 편집기가 다시 그려도 fresh-line을 하지 않게 A가 아닌 P)와
  # 끝의 `133;B`(여기부터 입력 칸)를 넣고, 처음 한 번 `133;A;redraw=last;cl=line`을 찍는다. `cl=line`은 줄 안 클릭 이동을 받는다는 밝힘이다.
  # `_bt_at_prompt`가 남아 있으면(덫이 불리지 않고 프롬프트가 다시 오면) PS1에 이미 표지가 있으므로 다시 더하지 않는다
  if [ -z "$_bt_at_prompt" ]; then
    _BT_SAVE_PS1="$PS1"
    _BT_SAVE_PS2="$PS2"
    PS1='\[\e]133;P;k=i\a\]'$PS1'\[\e]133;B\a\]'
    PS2='\[\e]133;P;k=s\a\]'$PS2'\[\e]133;B\a\]'
    # bash는 여러 줄 프롬프트의 앞 줄을 다시 그리지 않으므로 `\n` 뒤를 이어진 프롬프트(k=s)로 표시한다.
    # `$(...)`·백틱·`${...}` 안의 줄바꿈은 건드리지 않는다(#991, #1007): bash는 `\n`을 먼저 줄바꿈으로 풀고 치환을 하므로,
    # 안에 넣은 표지는 그 명령의 일부가 된다
    if [[ "$PS1" == *"\n"* || "$PS1" == *$'\n'* ]]; then
      # 같은 PS1이면 다시 읽지 않는다(283자 프롬프트에서 한 번에 6ms쯤, bash 3.2에서 한 번 잼)
      if [[ "$PS1" != "$_bt_mark_src" ]]; then
        _bt_mark_src="$PS1"
        _bt_mark_newlines "$PS1" '\[\e]133;P;k=s\a\]'
      fi
      PS1="$_bt_marked"
    fi
  fi
  if [ -n "${BLE_VERSION-}" ]; then
    # ble.sh는 커서 자리를 따로 세므로 fresh-line을 하는 A를 보내지 않는다(Ghostty와 같다)
    printf '\e]133;P;k=i\a'
  else
    printf '\e]133;A;redraw=last;cl=line\a'
  fi
  # 폴더 이름은 믿을 수 없는 글이다(Ghostty main #14859): 제어 문자를 지워 이름 안의 ESC·BEL이 OSC를 끊고 다른 OSC를 끼우지 못하게 한다.
  # printf의 %s는 역슬래시를 풀지 않는다. 터미널은 퍼센트 해독 없이 그대로 읽는 kitty-shell-cwd 모양을 받는다
  printf '\e]7;kitty-shell-cwd://%s%s\a' "${HOSTNAME//[[:cntrl:]]/}" "${PWD//[[:cntrl:]]/}"
  # path: 사용자의 rc가 PATH를 다시 쓴 뒤인 첫 프롬프트에서 한 번, 없을 때만 끝에 더한다
  if [ -n "$_bt_f_path" ] && [ -z "$_bt_path_done" ]; then
    _bt_path_done=1
    if [[ "$BT_BIN_DIR" == /* && "$BT_BIN_DIR" != *[:[:cntrl:]]* && ":$PATH:" != *":$BT_BIN_DIR:"* ]]; then
      PATH="$PATH:$BT_BIN_DIR"
    fi
  fi
  # cursor: 프롬프트에서는 깜박이는 막대
  [ -n "$_bt_f_cursor" ] && printf '\e[5 q'
  # title: 프롬프트에서는 폴더(길면 뒤 세 마디). 제어 문자는 공백으로
  if [ -n "$_bt_f_title" ]; then
    local d="$PWD" p1 p2 p3
    case "$d" in "$HOME" | "$HOME"/*) d="~${d#"$HOME"}" ;; esac
    p1="${d%/*}"; p2="${p1%/*}"; p3="${p2%/*}"
    if [ -n "$p3" ] && [ "$p3" != "$p2" ]; then d="…/${d#"$p3"/}"; fi
    printf '\e]2;%s\a' "${d//[[:cntrl:]]/ }"
  fi
  # 명령 글(#1021): 프롬프트를 낼 때의 기록 번호. 다음 명령 앞에서 번호가 늘었으면 친 줄이 기록에 들어간 것이다
  _bt_hist_last
  _bt_hist_seen="$_bt_hist_n"
  _bt_at_prompt=1
}
# 기록(history)의 마지막 줄을 _bt_hist_n(번호)·_bt_hist_t(글)에 담는다. 기록이 비었으면 번호는 빈 글
_bt_hist_last() {
  local h
  h=$(LC_ALL=C HISTTIMEFORMAT='' builtin history 1)
  h="${h#"${h%%[![:space:]]*}"}"
  _bt_hist_n="${h%%[!0-9]*}"
  # 번호 뒤는 고친 줄 표시('*' 또는 공백) 한 글자와 공백 한 칸이다
  _bt_hist_t="${h:${#_bt_hist_n}+2}"
}
_bt_preexec() {
  # 프롬프트에서 사람이 친 첫 명령에서만(PROMPT_COMMAND 안의 명령·자동 완성은 건너뛴다)
  [ -n "$COMP_LINE" ] && return
  [ -z "$_bt_at_prompt" ] && return
  _bt_at_prompt=
  # 표지를 더하기 전의 PS1·PS2로 되돌린다(명령이 PS1을 읽거나 `PS1=...`로 고치는 것을 표지가 가리지 않게)
  PS1="$_BT_SAVE_PS1"
  PS2="$_BT_SAVE_PS2"
  # 빈 줄에서 Enter만 치면 명령 없이 PROMPT_COMMAND가 다시 돌고, 덫은 그 첫 명령 앞에서 불린다(#342).
  # 맨 앞은 언제나 _bt_status이므로 그때는 명령이 아니다. 표지는 위에서 되돌렸으니 _bt_precmd가 한 벌만 다시 넣는다
  [ "$BASH_COMMAND" = _bt_status ] && return
  _bt_running=1
  # 명령 글은 친 줄 전체다(#1021, Ghostty·bash-preexec처럼 `history 1`). BASH_COMMAND는 단순 명령 하나라 ;·&&·| 뒤가 빠진다.
  # 기록에 들어가지 않은 줄(공백으로 시작·중복·기록 끔)이면 history 1이 앞 줄을 주므로 번호가 늘었을 때만 쓴다
  local cmd="$BASH_COMMAND"
  _bt_hist_last
  if [ -n "$_bt_hist_n" ] && [ "$_bt_hist_n" -gt "${_bt_hist_seen:-0}" ]; then
    cmd="$_bt_hist_t"
  fi
  cmd="${cmd//[[:cntrl:]]/ }"
  # cursor: 명령이 도는 동안은 원래 모양(DECSCUSR 0)
  [ -n "$_bt_f_cursor" ] && printf '\e[0 q'
  # title: 명령이 도는 동안은 명령 글(200자까지)
  [ -n "$_bt_f_title" ] && printf '\e]2;%s\a' "${cmd:0:200}"
  # 명령 글의 \와 ;는 VS Code 규칙으로 적는다(읽는 쪽이 첫 ;에서 끊는다)
  cmd="${cmd//\\/\\\\}"
  cmd="${cmd//;/\\x3b}"
  printf '\e]633;E;%s\a' "$cmd"
  printf '\e]133;C\a'
}
trap '_bt_preexec' DEBUG
# 종료 코드는 맨 앞에서 읽고, 표지는 맨 뒤에서 보낸다(DEBUG 덫이 PROMPT_COMMAND 안의 명령을 명령으로 세지 않게)
PROMPT_COMMAND="_bt_status${PROMPT_COMMAND:+;$PROMPT_COMMAND};_bt_precmd"
