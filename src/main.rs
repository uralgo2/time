use std::process::Command;
use std::env;
use std::io;
use winapi::um::processthreadsapi::{GetProcessTimes, GetCurrentProcess};
use winapi::um::winnt::HANDLE;
use winapi::shared::minwindef::FILETIME;

fn filetime_to_u64(ft: &FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn filetime_to_seconds(ft: &FILETIME) -> f64 {
    // FILETIME is 100-nanosecond intervals
    filetime_to_u64(ft) as f64 / 10_000_000.0
}

fn get_process_times() -> io::Result<(f64, f64)> {
    unsafe {
        let process: HANDLE = GetCurrentProcess();
        let mut creation_time: FILETIME = std::mem::zeroed();
        let mut exit_time: FILETIME = std::mem::zeroed();
        let mut kernel_time: FILETIME = std::mem::zeroed();
        let mut user_time: FILETIME = std::mem::zeroed();

        let success = GetProcessTimes(
            process,
            &mut creation_time,
            &mut exit_time,
            &mut kernel_time,
            &mut user_time,
        );

        if success == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok((
            filetime_to_seconds(&user_time),   // User time
            filetime_to_seconds(&kernel_time), // System time
        ))
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("Usage: time <command> [args...]");
        std::process::exit(1);
    }

    // Get initial process times
    let (start_user, start_sys) = get_process_times()?;
    let start_real = std::time::Instant::now();

    // Execute the command
    let status = Command::new(&args[0])
        .args(&args[1..])
        .status()
        .expect("Failed to execute command");

    // Get times after execution
    let real_duration = start_real.elapsed();
    let (end_user, end_sys) = get_process_times()?;

    // Calculate deltas
    let user_time = end_user - start_user;
    let sys_time = end_sys - start_sys;

    println!(
        "\nReal time: {:.3}s\nUser time: {:.3}s\nSys time: {:.3}s",
        real_duration.as_secs_f64(),
        user_time,
        sys_time
    );

    if !status.success() {
        if let Some(code) = status.code() {
            std::process::exit(code);
        } else {
            std::process::exit(1);
        }
    }

    Ok(())
}