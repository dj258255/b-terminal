//! kitty 세션 파일 쓰기·열기(#958)의 앱 쪽 연결. 배치를 글로 만드는 일은 `session_write`가 하고, 여기는 지금 창의 상태를
//! 계획으로 옮기고, 경로를 묻고, 덮어쓰기를 확인하고, `goto_session`으로 연다.
//! 이 길은 사용자가 쓴 키 묶음·메뉴·팔레트에서만 온다. 제어 소켓·OSC·AppleScript는 부르지 않는다(ADR-104)

use std::path::Path;

use winit::event_loop::ActiveEventLoop;

use super::{App, Pending, TitleTarget};
use crate::session_file::{PanePlan, TabPlan, WindowPlan};
use crate::session_layout::PlanNode;
use crate::split::{Axis, Node};
use bt_term::SpawnOptions;

/// 분할 트리를 칸 번호(`ids`에 든 차례)로 만든 계획 트리로 바꾼다
fn plan_node(node: &Node, ids: &[u64]) -> PlanNode {
    match node {
        Node::Leaf(id) => PlanNode::Leaf(ids.iter().position(|i| i == id).unwrap_or(0)),
        Node::Split {
            axis,
            ratio,
            first,
            second,
        } => PlanNode::Split {
            horizontal: *axis == Axis::Horizontal,
            ratio: *ratio,
            first: Box::new(plan_node(first, ids)),
            second: Box::new(plan_node(second, ids)),
        },
    }
}

impl App {
    /// 칸을 띄울 때 적어 둘 명령: 부른 쪽이 정한 프로그램과 인자(`-e`·세션 파일의 `launch`)만. 설정 `command`로 뜨는 기본 칸은 적지 않는다
    pub(super) fn launch_to_remember(&self, options: &SpawnOptions) -> Option<(String, Vec<String>)> {
        let program = options.program.clone()?;
        let default = self.default_spawn();
        if default.program.as_deref() == Some(program.as_str()) && default.args == options.args {
            return None;
        }
        Some((program, options.args.clone()))
    }

    /// 지금 모든 창의 배치를 계획으로 옮긴다. 쓰는 것은 칸을 띄운 명령(인자 배열)·작업 폴더·사람이 붙인 제목뿐이다.
    /// 칸 안의 셸이 띄운 프로그램(전경 프로세스)·화면 글·환경 변수는 보지 않는다
    pub(super) fn session_snapshot(&self) -> Vec<WindowPlan> {
        std::iter::once(&self.w)
            .chain(&self.others)
            .filter(|w| !w.tabs.is_empty() && !w.is_special())
            .map(|w| WindowPlan {
                title: w.window_title.clone(),
                active_tab: w.active.min(w.tabs.len() - 1),
                tabs: w
                    .tabs
                    .iter()
                    .map(|g| {
                        let ids = g.layout.leaves();
                        let panes = ids
                            .iter()
                            .map(|id| match self.panes.iter().find(|p| p.id == *id) {
                                Some(p) => PanePlan {
                                    program: p.launch.as_ref().map(|l| l.0.clone()),
                                    args: p.launch.as_ref().map(|l| l.1.clone()).unwrap_or_default(),
                                    cwd: crate::session_write::saved_cwd(
                                        p.cwd.as_deref(),
                                        crate::session_write::CwdFacts {
                                            at_prompt: p.session.cursor_at_prompt(),
                                            root_in_foreground: p.session.root_in_foreground(),
                                        },
                                        || p.session.root_cwd(),
                                        || p.session.cwd(),
                                    ),
                                    env: Vec::new(),
                                    title: p.user_title.clone(),
                                },
                                None => PanePlan::default(),
                            })
                            .collect();
                        TabPlan {
                            title: g.title.clone(),
                            panes,
                            tree: plan_node(&g.layout, &ids),
                            zoomed: false,
                            focus: ids.iter().position(|i| *i == g.focus).unwrap_or(0),
                        }
                    })
                    .collect(),
            })
            .collect()
    }

    /// `save_as_session[:경로]`. 경로가 없으면 입력 막대로 묻는다(kitty와 같다)
    pub(super) fn save_as_session(&mut self, path: Option<String>) {
        if self.session_snapshot().is_empty() {
            self.toast("저장할 창이 없습니다".to_string());
            return;
        }
        match path {
            Some(p) => self.save_session_to(&p, false),
            None => {
                self.w.palette = None;
                self.w.title_prompt = Some((TitleTarget::SaveSession, String::new()));
                self.request_redraw();
            }
        }
    }

    /// 경로를 풀어 지금 배치를 쓴다. 있는 파일이면 덮기 전에 묻는다. `typed`는 사람이 입력 막대에 친 경로다
    pub(super) fn save_session_to(&mut self, input: &str, typed: bool) {
        if input.trim().is_empty() {
            return;
        }
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let base = bt_core::config::bterminal_config_path()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let path = match crate::session_write::resolve_save_path(input, typed, &home, &base) {
            Ok(p) => p,
            Err(e) => {
                self.toast(format!("세션 파일 경로가 올바르지 않습니다: {e}"));
                return;
            }
        };
        let text = crate::session_write::to_text(&self.session_snapshot());
        match std::fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() => {
                self.toast(format!("폴더입니다. 파일 이름을 적어 주세요: {}", shown(&path)));
            }
            Ok(_) => {
                let message = format!("{} 파일이 있습니다. 덮어쓸까요?", shown(&path));
                self.ask(Pending::OverwriteSession { path, text }, message, "덮어쓰기");
            }
            Err(_) => self.write_session_file(&path, &text),
        }
    }

    /// 파일로 쓰고 결과를 알린다
    pub(super) fn write_session_file(&mut self, path: &Path, text: &str) {
        match crate::session_write::write_file(path, text) {
            Ok(()) => self.toast(format!("세션 파일을 저장했습니다: {}", shown(path))),
            Err(e) => {
                log::warn!("세션 파일 {}을 쓰지 못했습니다: {e}", path.display());
                self.toast(format!("세션 파일을 쓰지 못했습니다: {e}"));
            }
        }
    }

    /// `goto_session:경로`: 세션 파일을 읽어 그 배치를 연다. 첫 창은 지금 창에 탭으로 더하고 나머지 창은 새 창으로 연다
    pub(super) fn goto_session(&mut self, event_loop: &ActiveEventLoop, raw: &str) {
        if self.w.is_special() {
            self.toast("퀵 터미널과 패널에서는 세션 파일을 열 수 없습니다".to_string());
            return;
        }
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_default();
        let base = bt_core::config::bterminal_config_path()
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        let path = match crate::session_write::resolve_goto_path(raw, &home, &base, &|k| std::env::var(k).ok()) {
            Ok(p) => p,
            Err(e) => {
                self.toast(format!("세션 파일을 열 수 없습니다: {e}"));
                return;
            }
        };
        let plan = match self.read_session_plan(&path) {
            Ok(p) => p,
            Err(e) => {
                log::warn!("세션 파일 {}을 읽지 못했습니다: {e}", path.display());
                self.toast(format!("세션 파일을 읽지 못했습니다: {e}"));
                return;
            }
        };
        if !self.open_plan_windows(event_loop, &plan, true) {
            self.toast(format!("세션 파일에서 열 수 있는 칸이 없습니다: {}", shown(&path)));
        }
    }
}

/// 알림에 보일 경로: 제어 문자를 지우고 길이를 자른다
fn shown(path: &Path) -> String {
    bt_render::truncate(&bt_core::proto::printable(&path.to_string_lossy()), 80)
}
