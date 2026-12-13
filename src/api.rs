//! Stable C ABI exported by TICore-DLL.
//!
//! `TICore_Run` expects a NUL-terminated UTF-16 command line, including the
//! executable name. The host application must already be running elevated.

use std::panic::{catch_unwind, AssertUnwindSafe};

/// Select the LocalSystem token.
pub const TICORE_MODE_SYSTEM: u32 = 0;
/// Select the TrustedInstaller service token.
pub const TICORE_MODE_TRUSTED_INSTALLER: u32 = 1;
/// Do not move the duplicated token into the caller's interactive session.
pub const TICORE_FLAG_HEADLESS: u32 = 1;

const STATUS_OK: i32 = 0;
const STATUS_INVALID_ARGUMENT: i32 = 1;
const STATUS_OPERATION_FAILED: i32 = 2;
const STATUS_PANIC: i32 = 3;
const MAX_COMMAND_LINE_CHARS: usize = 32_768;

static VERSION: &[u8] = concat!(env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Returns the library version as a pointer to a static NUL-terminated UTF-8
/// string. The returned pointer remains valid for the lifetime of the DLL.
#[no_mangle]
pub extern "C" fn TICore_GetVersion() -> *const std::ffi::c_char {
    VERSION.as_ptr().cast()
}

/// Launches a process using a LocalSystem or TrustedInstaller primary token.
///
/// # Parameters
/// - `mode`: `TICORE_MODE_SYSTEM` or `TICORE_MODE_TRUSTED_INSTALLER`.
/// - `command_line`: NUL-terminated UTF-16 command line, including executable.
/// - `flags`: zero or `TICORE_FLAG_HEADLESS`.
/// - `error_buffer`: optional UTF-16 output buffer for an error description.
/// - `error_buffer_len`: capacity of `error_buffer`, measured in UTF-16 code units.
///
/// # Return values
/// - `0`: success.
/// - `1`: invalid argument.
/// - `2`: Windows operation failed; details are copied to `error_buffer`.
/// - `3`: an unexpected Rust panic was caught.
///
/// The caller must ensure that the host process is already elevated and that
/// the requested operation is authorized. This DLL does not display a UAC
/// prompt or attempt to elevate its host process.
///
/// # Safety
/// Non-null pointers must reference readable/writable memory of the stated
/// size for the duration of this call. `command_line` must be NUL-terminated
/// within `MAX_COMMAND_LINE_CHARS` UTF-16 code units.
#[no_mangle]
pub unsafe extern "C" fn TICore_Run(
    mode: u32,
    command_line: *const u16,
    flags: u32,
    error_buffer: *mut u16,
    error_buffer_len: u32,
) -> i32 {
    // SAFETY: The caller contract requires a writable buffer of this capacity.
    unsafe { clear_error_buffer(error_buffer, error_buffer_len as usize) };

    if command_line.is_null()
        || (mode != TICORE_MODE_SYSTEM && mode != TICORE_MODE_TRUSTED_INSTALLER)
        || (flags & !TICORE_FLAG_HEADLESS) != 0
        || (error_buffer.is_null() && error_buffer_len != 0)
    {
        write_error(error_buffer, error_buffer_len as usize, "invalid argument");
        return STATUS_INVALID_ARGUMENT;
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        let mut length = 0usize;
        // SAFETY: The caller contract requires a valid NUL-terminated UTF-16
        // buffer with a terminator within the documented maximum length.
        while length < MAX_COMMAND_LINE_CHARS {
            if unsafe { *command_line.add(length) } == 0 {
                break;
            }
            length += 1;
        }
        if length == 0 || length == MAX_COMMAND_LINE_CHARS {
            return Err("command line is empty or is not terminated within the limit".to_owned());
        }

        // SAFETY: The preceding bounded scan established that this range is
        // readable and excludes the terminating NUL.
        let wide = unsafe { std::slice::from_raw_parts(command_line, length) };
        let command = String::from_utf16(wide)
            .map_err(|_| "command line contains invalid UTF-16".to_owned())?;

        let headless = (flags & TICORE_FLAG_HEADLESS) != 0;
        let token = match mode {
            TICORE_MODE_SYSTEM => crate::token::acquire_system(!headless),
            TICORE_MODE_TRUSTED_INSTALLER => crate::token::acquire_ti(!headless),
            _ => unreachable!(),
        }
        .map_err(|error| format!("token acquisition failed: {error:#}"))?;

        crate::launch::spawn(&token, &command)
            .map_err(|error| format!("process launch failed: {error:#}"))?;
        Ok::<(), String>(())
    }));

    match result {
        Ok(Ok(())) => STATUS_OK,
        Ok(Err(message)) => {
            write_error(error_buffer, error_buffer_len as usize, &message);
            STATUS_OPERATION_FAILED
        }
        Err(_) => {
            write_error(error_buffer, error_buffer_len as usize, "unexpected panic in TICore-DLL");
            STATUS_PANIC
        }
    }
}

unsafe fn clear_error_buffer(buffer: *mut u16, capacity: usize) {
    if !buffer.is_null() && capacity > 0 {
        // SAFETY: The API contract requires a writable buffer of this capacity.
        unsafe { *buffer = 0 };
    }
}

fn write_error(buffer: *mut u16, capacity: usize, message: &str) {
    if buffer.is_null() || capacity == 0 {
        return;
    }
    let encoded: Vec<u16> = message.encode_utf16().take(capacity - 1).collect();
    // SAFETY: A non-null output buffer must have `capacity` writable UTF-16
    // code units according to the public API contract.
    unsafe {
        std::ptr::copy_nonoverlapping(encoded.as_ptr(), buffer, encoded.len());
        *buffer.add(encoded.len()) = 0;
    }
}
