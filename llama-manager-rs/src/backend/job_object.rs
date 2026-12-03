//! Windows Job Object wrapper used to guarantee child processes die with the app.
//!
//! The job is created with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`, so when the
//! last handle to it is closed — on explicit termination, on `Drop`, or when the
//! process exits/crashes — the OS terminates every process assigned to it.

use std::os::windows::io::AsRawHandle;
use std::process::Child;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
    SetInformationJobObject, TerminateJobObject,
};

/// Owns a Windows Job Object handle.
pub struct JobHandle(HANDLE);

// SAFETY: a job object handle is a process-independent kernel handle. Access to
// the wrapped child is already serialized by `ServerRuntime`'s mutex.
unsafe impl Send for JobHandle {}
unsafe impl Sync for JobHandle {}

impl JobHandle {
    /// Creates a kill-on-close job object. Returns `None` if the OS call fails.
    pub fn create() -> Option<Self> {
        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if job.is_null() {
            return None;
        }

        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        let ok = unsafe {
            SetInformationJobObject(
                job,
                JobObjectExtendedLimitInformation,
                &info as *const _ as *const core::ffi::c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if ok == 0 {
            unsafe { CloseHandle(job) };
            return None;
        }

        Some(Self(job))
    }

    /// Adds a spawned child (and, by inheritance, its descendants) to the job.
    pub fn assign(&self, child: &Child) -> bool {
        let process = child.as_raw_handle() as HANDLE;
        unsafe { AssignProcessToJobObject(self.0, process) != 0 }
    }

    /// Immediately terminates every process currently in the job.
    pub fn terminate(&self) {
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for JobHandle {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::cmd_exec::hidden_command;
    use std::process::{Child, Stdio};
    use std::time::{Duration, Instant};

    fn spawn_sleeper() -> Child {
        hidden_command("cmd")
            .args(["/C", "ping", "-n", "30", "127.0.0.1"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn sleeper")
    }

    #[test]
    fn terminating_the_job_kills_the_assigned_child() {
        let job = JobHandle::create().expect("create job");
        let mut child = spawn_sleeper();
        assert!(job.assign(&child), "assign child to job");

        let started = Instant::now();
        job.terminate();
        let _ = child.wait().expect("wait for child");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "child should be terminated, not left running"
        );
    }

    #[test]
    fn dropping_the_job_kills_the_child() {
        let job = JobHandle::create().expect("create job");
        let mut child = spawn_sleeper();
        assert!(job.assign(&child), "assign child to job");

        // Closing the last handle must trigger KILL_ON_JOB_CLOSE.
        let started = Instant::now();
        drop(job);
        let _ = child.wait().expect("wait for child");
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "child should die with the job handle"
        );
    }
}
