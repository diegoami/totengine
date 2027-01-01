//! The program in a process of its own: Python 3 with its standard library, given the text of the program over its input,
//! so that nothing is read from the disk. The client asks whether something has come and never waits.

use crate::programs::SOURCES;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex};

/// Takes the modules from the first line of its input and begins with `run`.
const LOADER: &str = "\
import importlib.abc, importlib.util, json, sys
first = json.loads(sys.stdin.readline())
class Given(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    def find_spec(self, name, path, target=None):
        if name not in first['modules']:
            return None
        whole = any(other.startswith(name + '.') for other in first['modules'])
        return importlib.util.spec_from_loader(name, self, is_package=whole)
    def exec_module(self, module):
        module.__file__ = 'totengine/tools/player/' + module.__name__.replace('.', '/') + '.py'
        exec(compile(first['modules'][module.__name__], module.__file__, 'exec'), module.__dict__)
sys.meta_path.insert(0, Given())
import beside
beside.main(importlib.import_module(first['run']))
";

/// No order is near as long.
const LONGEST: u64 = 1 << 20;
/// So much of what it says in its trouble is kept.
const TROUBLE: usize = 4000;

pub(super) enum Heard {
    Said(Value),
    Nothing,
    /// It has ended, or says what nobody understands; and the last of its complaint, if there is one.
    Ended(String),
}

pub(super) struct Link {
    child: Child,
    to: Option<Sender<String>>,
    from: Receiver<Option<Value>>,
    trouble: Arc<Mutex<Vec<u8>>>,
    /// All that it was told.
    #[cfg(test)]
    pub(super) told: std::cell::RefCell<Vec<String>>,
}

/// The interpreters to try, one after the other.
fn pythons() -> Vec<std::ffi::OsString> {
    match std::env::var_os("TOTENGINE_PYTHON") {
        Some(own) => vec![own],
        None => ["python3", "python"].map(Into::into).to_vec(),
    }
}

impl Link {
    /// Starts the program `module` and tells it which game it sits in.
    pub(super) fn start(module: &str, game: &Value) -> Result<Self, String> {
        Self::start_with(&pythons(), &SOURCES, module, game)
    }

    pub(super) fn start_with(
        pythons: &[std::ffi::OsString],
        sources: &[(&str, &str)],
        module: &str,
        game: &Value,
    ) -> Result<Self, String> {
        let mut child = None;
        for python in pythons {
            let mut command = Command::new(python);
            // Alone: without the person's own modules, settings and folder.
            command
                .args(["-I", "-X", "utf8", "-u", "-c", LOADER])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                // No window of its own.
                command.creation_flags(0x0800_0000);
            }
            if let Ok(started) = command.spawn() {
                child = Some(started);
                break;
            }
        }
        let mut child = child.ok_or("Python 3 is not installed here, and the program needs it")?;
        let (input, output, errors) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take());
        let (Some(mut input), Some(output), Some(mut errors)) = (input, output, errors) else {
            let _ = child.kill();
            return Err("the program could not be spoken to".into());
        };
        let (to, lines) = channel::<String>();
        std::thread::spawn(move || {
            // A program that does not listen holds up this thread and nobody else.
            for line in lines {
                if writeln!(input, "{line}")
                    .and_then(|()| input.flush())
                    .is_err()
                {
                    break;
                }
            }
        });
        let (tell, from) = channel();
        std::thread::spawn(move || {
            let mut output = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                let read = output.by_ref().take(LONGEST).read_until(b'\n', &mut line);
                let said = match read {
                    Ok(0) | Err(_) => None,
                    Ok(_) => serde_json::from_slice::<Value>(&line)
                        .ok()
                        .filter(Value::is_object),
                };
                let over = said.is_none();
                if tell.send(said).is_err() || over {
                    break;
                }
            }
        });
        let trouble = Arc::new(Mutex::new(Vec::new()));
        let kept = trouble.clone();
        std::thread::spawn(move || {
            let mut some = [0; 1024];
            while let Ok(n @ 1..) = errors.read(&mut some) {
                let Ok(mut kept) = kept.lock() else { break };
                kept.extend_from_slice(&some[..n]);
                let more = kept.len().saturating_sub(TROUBLE);
                kept.drain(..more);
            }
        });
        let modules: serde_json::Map<String, Value> = sources
            .iter()
            .map(|(name, text)| (name.to_string(), json!(text)))
            .collect();
        let link = Self {
            child,
            to: Some(to),
            from,
            trouble,
            #[cfg(test)]
            told: Default::default(),
        };
        link.say(&json!({"modules": modules, "run": module}));
        link.say(game);
        Ok(link)
    }

    pub(super) fn say(&self, value: &Value) {
        #[cfg(test)]
        self.told.borrow_mut().push(value.to_string());
        if let Some(to) = &self.to {
            let _ = to.send(value.to_string());
        }
    }

    pub(super) fn hear(&self) -> Heard {
        match self.from.try_recv() {
            Ok(Some(said)) => Heard::Said(said),
            Err(TryRecvError::Empty) => Heard::Nothing,
            Ok(None) | Err(TryRecvError::Disconnected) => Heard::Ended(self.complaint()),
        }
    }

    /// The last line of what Python said as it stopped.
    pub(super) fn complaint(&self) -> String {
        // The line may come a moment after the end of the other output.
        std::thread::sleep(std::time::Duration::from_millis(30));
        let text = self
            .trouble
            .lock()
            .map_or_else(|_| Vec::new(), |t| t.clone());
        let text = String::from_utf8_lossy(&text);
        let last = text.lines().rev().find(|l| !l.trim().is_empty());
        last.unwrap_or_default().trim().chars().take(200).collect()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.to = None;
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
