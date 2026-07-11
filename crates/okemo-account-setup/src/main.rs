use std::fs;
use std::io::{self, BufRead, Write};
use std::process::{Command, Stdio};

use okemo_account_setup::{validate_password, validate_username};

const COMPLETION_MARKER: &str = "/run/okemodos-live-account";

struct EchoGuard;

impl EchoGuard {
    fn disable() -> io::Result<Self> {
        let status = Command::new("stty").arg("-echo").status()?;
        if !status.success() {
            return Err(io::Error::other("could not disable terminal echo"));
        }
        Ok(Self)
    }
}

impl Drop for EchoGuard {
    fn drop(&mut self) {
        let _ = Command::new("stty").arg("echo").status();
        println!();
    }
}

fn prompt(label: &str) -> io::Result<String> {
    print!("{label}: ");
    io::stdout().flush()?;
    let mut value = String::new();
    if io::stdin().lock().read_line(&mut value)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "input closed",
        ));
    }
    Ok(value.trim_end_matches(['\r', '\n']).to_owned())
}

fn prompt_password(label: &str) -> io::Result<String> {
    print!("{label}: ");
    io::stdout().flush()?;
    let guard = EchoGuard::disable()?;
    let mut value = String::new();
    if io::stdin().lock().read_line(&mut value)? == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "input closed",
        ));
    }
    drop(guard);
    Ok(value.trim_end_matches(['\r', '\n']).to_owned())
}

fn command_succeeded(command: &mut Command, failure: &str) -> io::Result<()> {
    if command.status()?.success() {
        Ok(())
    } else {
        Err(io::Error::other(failure))
    }
}

fn create_account(username: &str, password: &str) -> io::Result<()> {
    command_succeeded(
        Command::new("useradd")
            .args([
                "--create-home",
                "--shell",
                "/bin/bash",
                "--groups",
                "sudo",
                username,
            ]),
        "useradd failed",
    )?;

    let result = (|| {
        let mut child = Command::new("chpasswd").stdin(Stdio::piped()).spawn()?;
        child
            .stdin
            .take()
            .ok_or_else(|| io::Error::other("chpasswd input was unavailable"))?
            .write_all(format!("{username}:{password}\n").as_bytes())?;

        if !child.wait()?.success() {
            return Err(io::Error::other("could not set the account password"));
        }

        fs::write(COMPLETION_MARKER, username)?;
        command_succeeded(
            Command::new("usermod").args(["--lock", "live"]),
            "could not lock the bootstrap live account",
        )
    })();

    if let Err(error) = result {
        let _ = fs::remove_file(COMPLETION_MARKER);
        let cleanup = Command::new("userdel").args(["--remove", username]).status();
        return match cleanup {
            Ok(status) if status.success() => Err(error),
            Ok(_) => Err(io::Error::other(format!(
                "{error}; could not remove the incomplete account"
            ))),
            Err(cleanup_error) => Err(io::Error::other(format!(
                "{error}; account cleanup failed: {cleanup_error}"
            ))),
        };
    }

    Ok(())
}

fn account_exists(username: &str) -> io::Result<bool> {
    let user_exists = Command::new("getent")
        .args(["passwd", username])
        .status()?
        .success();
    let group_exists = Command::new("getent")
        .args(["group", username])
        .status()?
        .success();
    Ok(user_exists || group_exists)
}

fn run() -> io::Result<()> {
    if fs::exists(COMPLETION_MARKER)? {
        return Ok(());
    }

    println!("\nOkemoDOS live session setup");
    println!("Create the temporary account used until this computer is restarted.\n");

    loop {
        let username = prompt("Username")?;
        if let Err(message) = validate_username(&username) {
            eprintln!("{message}\n");
            continue;
        }
        if account_exists(&username)? {
            eprintln!("that username is unavailable\n");
            continue;
        }

        let password = prompt_password("Password")?;
        if let Err(message) = validate_password(&password) {
            eprintln!("{message}\n");
            continue;
        }

        let confirmation = prompt_password("Confirm password")?;
        if password != confirmation {
            eprintln!("passwords do not match\n");
            continue;
        }

        create_account(&username, &password)?;
        println!("Account created. Sign in as {username}.\n");
        return Ok(());
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Account setup failed: {error}");
        std::process::exit(1);
    }
}
