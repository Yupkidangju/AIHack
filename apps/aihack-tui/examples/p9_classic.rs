#[cfg(windows)]
mod driver {

    use std::{
        io::{Read, Write},
        sync::mpsc::{self, Receiver},
        thread,
        time::{Duration, Instant},
    };

    use portable_pty::{native_pty_system, CommandBuilder, PtySize};

    fn wait_for(rx: &Receiver<Vec<u8>>, transcript: &mut Vec<u8>, needle: &[u8]) {
        let deadline = Instant::now() + Duration::from_secs(20);
        while !transcript
            .windows(needle.len())
            .any(|window| window == needle)
        {
            let remaining = deadline.saturating_duration_since(Instant::now());
            assert!(!remaining.is_zero(), "ConPTY output timeout: {:?}", needle);
            let chunk = rx.recv_timeout(remaining).unwrap_or_else(|error| {
                panic!(
                    "ConPTY reader stopped for {:?}: {error:?}; transcript={}",
                    needle,
                    String::from_utf8_lossy(transcript)
                )
            });
            transcript.extend_from_slice(&chunk);
        }
    }

    pub fn run() {
        let args: Vec<_> = std::env::args().collect();
        assert_eq!(args.len(), 6);
        assert!(args[5].bytes().all(|b| b.is_ascii_alphanumeric()));
        let dir = std::path::Path::new(&args[2]);
        let restoring = !matches!(args[3].as_str(), "new" | "named");
        let broken = args[3] == "broken";
        assert!(dir.join("p9-sandbox").is_file());
        let pair = native_pty_system()
            .openpty(PtySize {
                rows: 24,
                cols: 80,
                pixel_width: 0,
                pixel_height: 0,
            })
            .unwrap();
        let mut command = CommandBuilder::new(&args[1]);
        command.args(["--seed", "42", "--save-dir"]);
        command.arg(dir);
        command.cwd(dir);
        command.env("TERM", "xterm-256color");
        let mut child = pair.slave.spawn_command(command).unwrap();
        drop(pair.slave);
        let mut reader = pair.master.try_clone_reader().unwrap();
        let mut writer = pair.master.take_writer().unwrap();
        let (tx, rx) = mpsc::channel();
        let reader_thread = thread::spawn(move || {
            let mut buffer = [0u8; 4096];
            while let Ok(count) = reader.read(&mut buffer) {
                if count == 0 || tx.send(buffer[..count].to_vec()).is_err() {
                    break;
                }
            }
        });
        let mut transcript = rx.recv_timeout(Duration::from_secs(20)).unwrap();
        if transcript.windows(4).any(|window| window == b"\x1b[6n") {
            writer.write_all(b"\x1b[1;1R").unwrap();
            writer.flush().unwrap();
        }
        wait_for(&rx, &mut transcript, b"Press Enter to Start");
        if restoring {
            writer.write_all(b"L").unwrap();
            writer.flush().unwrap();
        } else {
            writer.write_all(b"\r").unwrap();
            writer.flush().unwrap();
            wait_for(&rx, &mut transcript, b"Character Creation");
            thread::sleep(Duration::from_millis(650));
            if args[3] == "named" {
                writer.write_all("\x1bOQ별빛 42\r".as_bytes()).unwrap();
            } else {
                writer.write_all(b"\x1bOR").unwrap();
            }
            writer.flush().unwrap();
            thread::sleep(Duration::from_millis(750));
            writer.write_all(b"1").unwrap();
            writer.flush().unwrap();
        }
        wait_for(
            &rx,
            &mut transcript,
            if broken {
                b"STORAGE ERROR"
            } else {
                b"COMMANDS"
            },
        );
        let save = dir.join("quick-save.json");
        let modified = || save.metadata().and_then(|m| m.modified()).ok();
        let mut i = 0;
        for k in args[4].bytes() {
            thread::sleep(Duration::from_millis(650));
            let previous = modified();
            writer.write_all(&[if k == b'^' { 27 } else { k }]).unwrap();
            writer.flush().unwrap();
            if k == b'S' {
                // 거절 직후에는 같은 바이트로 교체된다. 이전 파일을 그대로 읽는 오탐을 막는다.
                let deadline = Instant::now() + Duration::from_secs(12);
                while modified().is_none_or(|now| Some(now) == previous) {
                    if Instant::now() >= deadline {
                        let _ = child.kill();
                        panic!("quick save was not replaced at checkpoint {i}");
                    }
                    thread::sleep(Duration::from_millis(50));
                }
                std::fs::copy(&save, dir.join(format!("{}-{i}.json", args[5]))).unwrap();
                i += 1;
            }
        }
        thread::sleep(Duration::from_millis(450));
        for chunk in rx.try_iter() {
            transcript.extend(chunk);
        }
        std::fs::write(dir.join(format!("{}.ansi", args[5])), &transcript).unwrap();
        for key in [b"Q", b"y"] {
            thread::sleep(Duration::from_millis(850));
            if child.try_wait().unwrap().is_some() {
                break;
            }
            writer.write_all(key).unwrap();
            writer.flush().unwrap();
        }
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(status.success());
                break;
            }
            if Instant::now() >= deadline {
                child.kill().unwrap();
                panic!("save/load ConPTY child did not exit");
            }
            thread::sleep(Duration::from_millis(10));
        }
        drop(writer);
        drop(pair.master);
        drop(rx);
        reader_thread.join().unwrap();
    }
}
fn main() {
    #[cfg(windows)]
    driver::run();
}
