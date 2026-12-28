//! Runs days written in Common Lisp with SBCL: list one as `dayNN = lisp` in
//! [`crate::main!`] and write it in `src/dayNN.lisp`.

use anyhow::{Context, Result, bail};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Declares one day module for [`crate::main!`]: `dayNN` is `mod dayNN;`, and
/// `dayNN lisp` is a module whose `part1` and `part2` call `src/dayNN.lisp`'s
/// `dayNN::part1` and `dayNN::part2` on the input, and whose test runs its `dayNN::test`.
#[doc(hidden)]
#[macro_export]
macro_rules! day_module {
    ($day:ident) => {
        mod $day;
    };
    ($day:ident lisp) => {
        mod $day {
            const MODULE: &str = module_path!();

            pub fn part1(input: &str) -> $crate::anyhow::Result<String> {
                $crate::lisp::part(env!("CARGO_MANIFEST_DIR"), MODULE, 1, input)
            }

            pub fn part2(input: &str) -> $crate::anyhow::Result<String> {
                $crate::lisp::part(env!("CARGO_MANIFEST_DIR"), MODULE, 2, input)
            }

            #[cfg(test)]
            mod tests {
                #[test]
                fn lisp_example() -> $crate::anyhow::Result<()> {
                    $crate::lisp::test(env!("CARGO_MANIFEST_DIR"), super::MODULE)
                }
            }
        }
    };
}

/// Returns what `(dayNN::partN input)` returns, printed with `princ`.
/// Anything the Lisp code prints goes to stderr, so debug output never mixes into the answer.
pub fn part(crate_dir: &str, module: &str, part: u8, input: &str) -> Result<String> {
    let day = day_name(module);
    let call = format!(
        "(let* ((answer-stream *standard-output*)
                (input (with-output-to-string (s)
                         (loop with buf = (make-string 65536)
                               for n = (read-sequence buf *standard-input*)
                               while (plusp n) do (write-string buf s :end n))))
                (answer (let ((*standard-output* *error-output*))
                          ({day}::part{part} input))))
           (princ answer answer-stream))"
    );
    sbcl(crate_dir, day, &call, input)
}

/// Runs `(dayNN::test)`, which fails by signalling an error, usually from `assert`.
pub fn test(crate_dir: &str, module: &str) -> Result<()> {
    let day = day_name(module);
    sbcl(crate_dir, day, &format!("({day}::test)"), "").map(drop)
}

/// `aoc_2026::day04` -> `day04`.
fn day_name(module: &str) -> &str {
    module.rsplit("::").next().unwrap_or(module)
}

/// Prints an unhandled error's message and exits 1, in place of the full backtrace
/// `--non-interactive` prints. Sly is the place to debug one.
const QUIT_ON_ERROR: &str = "(setf sb-ext:*invoke-debugger-hook*
   (lambda (condition hook)
     (declare (ignore hook))
     (format *error-output* \"~a~%\" condition)
     (finish-output *error-output*)
     (sb-ext:exit :code 1 :abort t)))";

/// Loads `src/<day>.lisp` with `:aoc-cargo` in `*features*`, so the file can skip
/// work meant for the REPL (`#-aoc-cargo (main)`), then evaluates `form`.
/// Returns stdout; passes stderr on, or puts it in the error when SBCL fails.
fn sbcl(crate_dir: &str, day: &str, form: &str, stdin: &str) -> Result<String> {
    let file = Path::new(crate_dir).join(format!("src/{day}.lisp"));
    if !file.exists() {
        bail!("{} does not exist; run ./new-day", file.display());
    }
    let file = file
        .display()
        .to_string()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");
    // Separate --eval forms: SBCL reads each one only after running the one
    // before, so `form` can name the package the file defines.
    let mut child = Command::new("sbcl")
        .args([
            "--noinform",
            "--non-interactive",
            "--no-sysinit",
            "--no-userinit",
        ])
        .args(["--eval", QUIT_ON_ERROR])
        .args(["--eval", "(push :aoc-cargo *features*)"])
        .args([
            "--eval",
            &format!("(let ((*standard-output* *error-output*)) (load \"{file}\"))"),
        ])
        .args(["--eval", form])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("could not start sbcl; install it with brew install sbcl")?;
    let mut pipe = child.stdin.take().context("no stdin")?;
    // Written from another thread: SBCL reads stdin only after loading the file,
    // and an input bigger than the pipe buffer would block us before then.
    // A write error means SBCL exited first, which its exit status reports.
    let out = std::thread::scope(|s| {
        s.spawn(move || pipe.write_all(stdin.as_bytes()));
        child.wait_with_output()
    })?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        bail!("{day}.lisp failed:\n{}", stderr.trim_end());
    }
    eprint!("{stderr}");
    Ok(String::from_utf8(out.stdout)?)
}
