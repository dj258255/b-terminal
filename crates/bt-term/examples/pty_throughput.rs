//! 실제 PTY 길의 출력 처리량 벤치(실험 E29, #981). E28(`throughput.rs`)이 재지 못한 PTY 읽기와 락 경합 몫을 창 없이 층별로 잰다.
//!
//! 쓰는 법: `cargo run --release -p bt-term --example pty_throughput -- [runs] [단계…]`(기본: 5번, 모든 단계)
//!
//! 단계(뒤 단계가 앞 단계에 층을 하나씩 더한다):
//! 1. raw: PTY를 열어 `/bin/sh -c 'seq 1 3000000'`을 띄우고 64KiB로 읽어 버린다(엔진 없음)
//! 2. session: `Session`(읽기 스레드: 스캐너 + 엔진 락 + `advance` + `sink`)에 같은 명령을 띄운다. sink는 수만 센다
//! 3. snap: 2에 더해 다른 스레드가 `E29_SNAP_MS`(기본 8)ms마다 `Session::snapshot`을 뜬다(그리기 스레드가 엔진 락을 잡는 몫 흉내)
//! 4. scroll: 3에 `scroll_on_output`을 켠다(읽기마다 락을 한 번 더 잡는 길)
//!
//! 환경 변수 `E29_CMD`로 명령을 바꾼다(기본 `seq 1 3000000`). `E29_LAZY_US`를 주면 raw 단계가 1024바이트보다 짧게 읽힌 뒤 그만큼(µs, 0은 양보만) 쉰다. 시험 묶음에서 돌지 않는다(예제는 빌드만 된다).

use std::io::Read;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use bt_core::theme::Theme;
use bt_term::{GridSize, Session, SessionEvent, SpawnOptions};
use portable_pty::{CommandBuilder, PtySize, native_pty_system};

const COLS: u16 = 124;
const ROWS: u16 = 40;

fn command() -> String {
    std::env::var("E29_CMD").unwrap_or_else(|_| "seq 1 3000000".into())
}

/// 한 번 잰 값
struct Sample {
    secs: f64,
    /// 읽은 바이트(raw) 또는 `Output` 사건 수(session 쪽)
    count: u64,
    /// 읽기 횟수(raw) 또는 뜬 스냅샷 수
    extra: u64,
    /// 스냅샷 한 번의 가장 긴 시간(ms)
    worst_ms: f64,
}

fn raw() -> anyhow::Result<Sample> {
    let pair = native_pty_system().openpty(PtySize {
        rows: ROWS,
        cols: COLS,
        pixel_width: 0,
        pixel_height: 0,
    })?;
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.args(["-c", &command()]);
    let mut reader = pair.master.try_clone_reader()?;
    let started = Instant::now();
    let mut child = pair.slave.spawn_command(cmd)?;
    drop(pair.slave);
    let mut buf = vec![0u8; 64 * 1024];
    let (mut bytes, mut reads) = (0u64, 0u64);
    let lazy = std::env::var("E29_LAZY_US")
        .ok()
        .and_then(|v| v.parse().ok())
        .map(Duration::from_micros);
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                bytes += n as u64;
                reads += 1;
                // 짧게 읽혔으면 잠깐 쉬어 쓰는 쪽이 더 쌓게 한다(읽기 횟수를 줄이면 빨라지는지 보는 시험)
                if let Some(d) = lazy
                    && n < 1024
                {
                    if d.is_zero() {
                        std::thread::yield_now();
                    } else {
                        std::thread::sleep(d);
                    }
                }
            }
        }
    }
    let secs = started.elapsed().as_secs_f64();
    let _ = child.wait();
    Ok(Sample {
        secs,
        count: bytes,
        extra: reads,
        worst_ms: 0.0,
    })
}

fn session(snapshots: bool, scroll_on_output: bool) -> anyhow::Result<Sample> {
    let outputs = Arc::new(AtomicU64::new(0));
    let exited = Arc::new(AtomicBool::new(false));
    let (o, e) = (outputs.clone(), exited.clone());
    let sink: bt_term::EventSink = Arc::new(move |ev| match ev {
        SessionEvent::Output => {
            o.fetch_add(1, Ordering::Relaxed);
        }
        SessionEvent::Exited(_) => e.store(true, Ordering::Release),
        _ => {}
    });
    let options = SpawnOptions {
        program: Some("/bin/sh".into()),
        args: vec!["-c".into(), command()],
        scrollback: bt_core::config::scrollback_rows(Some(50_000_000), None),
        scroll_on_output,
        ..SpawnOptions::default()
    };
    let started = Instant::now();
    let s = Session::spawn(options, GridSize::new(COLS, ROWS), Theme::default(), sink)?;
    let every = Duration::from_millis(
        std::env::var("E29_SNAP_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(8),
    );
    let (mut shots, mut worst) = (0u64, Duration::ZERO);
    while !exited.load(Ordering::Acquire) {
        if snapshots {
            let t = Instant::now();
            std::hint::black_box(s.snapshot());
            worst = worst.max(t.elapsed());
            shots += 1;
            std::thread::sleep(every);
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Ok(Sample {
        secs: started.elapsed().as_secs_f64(),
        count: outputs.load(Ordering::Relaxed),
        extra: shots,
        worst_ms: worst.as_secs_f64() * 1000.0,
    })
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let runs: usize = args.next().and_then(|v| v.parse().ok()).unwrap_or(5);
    let mut stages: Vec<String> = args.collect();
    if stages.is_empty() {
        stages = ["raw", "session", "snap", "scroll"].map(String::from).to_vec();
    }
    println!("명령: {} / {COLS}x{ROWS} / {runs}번", command());
    for stage in &stages {
        let mut secs = Vec::new();
        for _ in 0..runs {
            let s = match stage.as_str() {
                "raw" => raw()?,
                "session" => session(false, false)?,
                "snap" => session(true, false)?,
                "scroll" => session(true, true)?,
                other => anyhow::bail!("모르는 단계: {other}"),
            };
            let detail = match stage.as_str() {
                "raw" => format!(
                    "{} 바이트, 읽기 {}번(한 번에 {} 바이트)",
                    s.count,
                    s.extra,
                    s.count / s.extra.max(1)
                ),
                _ => format!(
                    "Output {}번, 스냅샷 {}번(가장 긴 것 {:.2}ms)",
                    s.count, s.extra, s.worst_ms
                ),
            };
            println!("  {stage}: {:.3}초  {detail}", s.secs);
            secs.push(s.secs);
        }
        secs.sort_by(f64::total_cmp);
        println!(
            "{stage}: 가운데 {:.3}초 (범위 {:.3}~{:.3})",
            secs[secs.len() / 2],
            secs[0],
            secs[secs.len() - 1]
        );
    }
    Ok(())
}
