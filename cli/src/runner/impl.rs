use super::*;

/// Native and testable stream-injected CLI entrypoints on [`CliApp`].
impl CliApp {
    /// Executes `euv-agent-cli` using the live process arguments and standard I/O streams, returning the deterministic exit code.
    ///
    /// # Returns
    ///
    /// - `i32` - Deterministic CLI exit code (`0`, `1`, `2`, `3`, or `130`).
    #[must_use]
    pub fn run_from_env() -> i32 {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let args: Vec<String> = env::args().skip(1).collect();
            let stdin_handle: io::Stdin = stdin();
            let mut stdout_handle: io::Stdout = stdout();
            let mut stderr_handle: io::Stderr = stderr();
            let stdin_is_tty: bool = stdin_handle.is_terminal();
            let stdout_is_tty: bool = stdout_handle.is_terminal();
            let needs_signal: bool = matches!(
                CliArgs::parse_from_iter(args.clone()).map(|a: CliArgs| a.get_command().clone()),
                Ok(CliCommand::Chat | CliCommand::Run { .. })
            );
            let cancel_flag: Option<Arc<AtomicBool>> = if needs_signal {
                let flag: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
                spawn_ctrl_c_watcher(&flag);
                Some(flag)
            } else {
                None
            };
            let mut stdin_lock: io::StdinLock<'_> = stdin_handle.lock();
            run_cli_with_context(
                args,
                (&mut stdin_lock, &mut stdout_handle, &mut stderr_handle),
                (stdin_is_tty, stdout_is_tty),
                cancel_flag.as_ref(),
            )
        }
        #[cfg(target_arch = "wasm32")]
        {
            EXIT_RUNTIME_ERROR
        }
    }

    /// Executes `euv-agent-cli` against explicit arguments and injectable `stdin`, `stdout`, and `stderr` streams for deterministic in-process testing.
    ///
    /// # Arguments
    ///
    /// - `Vec<String>` - CLI argument tokens excluding the executable name.
    /// - `&mut R` - Buffered input stream supplying REPL lines, piped stdin prompts, or approval choices.
    /// - `&mut W` - Primary output stream receiving assistant replies, tables, or JSON documents.
    /// - `&mut E` - Secondary diagnostic stream receiving tool progress, prompts, and errors.
    ///
    /// # Returns
    ///
    /// - `i32` - Deterministic CLI exit code (`0`, `1`, `2`, `3`, or `130`).
    #[must_use]
    pub fn run_with_io<R, W, E>(
        args: Vec<String>,
        stdin: &mut R,
        stdout: &mut W,
        stderr: &mut E,
    ) -> i32
    where
        R: BufRead,
        W: Write,
        E: Write,
    {
        run_cli_with_context(args, (stdin, stdout, stderr), (true, false), None)
    }
}
