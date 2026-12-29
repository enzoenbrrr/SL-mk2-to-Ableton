//! Zero-dependency native Windows WinMM MIDI SysEx wrapper + 1ms timer guard
//! + Ctrl+C console signal handler.
//!
//! Struct layouts (`MIDIHDR`, `MIDIINCAPSW`, `MIDIOUTCAPSW`) strictly match
//! Microsoft's Win32 `mmeapi.h` (`#[repr(C, packed(1))]`).

use std::ffi::c_void;
use std::mem::{size_of, zeroed};
use std::ptr::{addr_of, null_mut};
use std::sync::atomic::{compiler_fence, AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

const MMSYSERR_NOERROR: u32 = 0;
pub const MMSYSERR_ALLOCATED: u32 = 4;
pub const MMSYSERR_INVALHANDLE: u32 = 5;
pub const MMSYSERR_NODRIVER: u32 = 6;
pub const MIDIERR_NOTREADY: u32 = 67;
const MHDR_DONE: u32 = 0x0000_0001;
const CALLBACK_FUNCTION: u32 = 0x0003_0000;
const MIM_LONGDATA: u32 = 0x3C4;
const MIM_CLOSE: u32 = 0x3C2;

const SYSEX_BUF_SIZE: usize = 1024;
const SYSEX_BUF_COUNT: usize = 8;

type HmidiIn = *mut c_void;
type HmidiOut = *mut c_void;
type MidiInProc = extern "system" fn(HmidiIn, u32, usize, usize, usize);
type ConsoleCtrlHandler = extern "system" fn(u32) -> i32;

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct MidiInCapsW {
    w_mid: u16,
    w_pid: u16,
    v_driver_version: u32,
    sz_pname: [u16; 32],
    dw_support: u32,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct MidiOutCapsW {
    w_mid: u16,
    w_pid: u16,
    v_driver_version: u32,
    sz_pname: [u16; 32],
    w_technology: u16,
    w_voices: u16,
    w_notes: u16,
    w_channel_mask: u16,
    dw_support: u32,
}

#[repr(C, packed(1))]
#[derive(Clone, Copy)]
struct MidiHdr {
    lp_data: *mut u8,
    dw_buffer_length: u32,
    dw_bytes_recorded: u32,
    dw_user: usize,
    dw_flags: u32,
    lp_next: *mut MidiHdr,
    reserved: usize,
    dw_offset: u32,
    dw_reserved: [usize; 8],
}

#[link(name = "winmm")]
extern "system" {
    fn timeBeginPeriod(u_period: u32) -> u32;
    fn timeEndPeriod(u_period: u32) -> u32;

    fn midiInGetNumDevs() -> u32;
    fn midiOutGetNumDevs() -> u32;
    fn midiInGetDevCapsW(u_device_id: usize, pmic: *mut MidiInCapsW, cbmic: u32) -> u32;
    fn midiOutGetDevCapsW(u_device_id: usize, pmoc: *mut MidiOutCapsW, cbmoc: u32) -> u32;

    fn midiInOpen(
        phmi: *mut HmidiIn,
        u_device_id: u32,
        dw_callback: usize,
        dw_instance: usize,
        fdw_open: u32,
    ) -> u32;
    fn midiInPrepareHeader(hmi: HmidiIn, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiInUnprepareHeader(hmi: HmidiIn, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiInAddBuffer(hmi: HmidiIn, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiInStart(hmi: HmidiIn) -> u32;
    fn midiInStop(hmi: HmidiIn) -> u32;
    fn midiInReset(hmi: HmidiIn) -> u32;
    fn midiInClose(hmi: HmidiIn) -> u32;

    fn midiOutOpen(
        phmo: *mut HmidiOut,
        u_device_id: u32,
        dw_callback: usize,
        dw_instance: usize,
        fdw_open: u32,
    ) -> u32;
    fn midiOutPrepareHeader(hmo: HmidiOut, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiOutUnprepareHeader(hmo: HmidiOut, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiOutLongMsg(hmo: HmidiOut, pmh: *mut MidiHdr, cbmh: u32) -> u32;
    fn midiOutReset(hmo: HmidiOut) -> u32;
    fn midiOutClose(hmo: HmidiOut) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(handler: Option<ConsoleCtrlHandler>, add: i32) -> i32;
    fn OpenProcess(dw_desired_access: u32, b_inherit_handle: i32, dw_process_id: u32) -> *mut c_void;
    fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
    fn CloseHandle(h_object: *mut c_void) -> i32;
}

const PROCESS_SYNCHRONIZE: u32 = 0x0010_0000;
const WAIT_OBJECT_0: u32 = 0;

/// Watches a parent process (e.g. Ableton Live 12) and reports when it exits
/// so an auto-launched bridge can cleanly log out of the SL mk2 and terminate.
pub struct ParentProcessWatcher {
    handle: *mut c_void,
}

impl ParentProcessWatcher {
    pub fn open(pid: u32) -> Option<Self> {
        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
        if handle.is_null() {
            None
        } else {
            Some(Self { handle })
        }
    }

    pub fn has_exited(&self) -> bool {
        unsafe { WaitForSingleObject(self.handle, 0) == WAIT_OBJECT_0 }
    }
}

impl Drop for ParentProcessWatcher {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe {
                CloseHandle(self.handle);
            }
            self.handle = null_mut();
        }
    }
}

// ---------------------------------------------------------------------------
// Ctrl+C / Console Close Handler
// ---------------------------------------------------------------------------
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "system" fn console_ctrl_handler(_ctrl_type: u32) -> i32 {
    STOP_REQUESTED.store(true, Ordering::SeqCst);
    1
}

pub fn install_ctrl_c_handler() {
    unsafe {
        SetConsoleCtrlHandler(Some(console_ctrl_handler), 1);
    }
}

pub fn is_stop_requested() -> bool {
    STOP_REQUESTED.load(Ordering::SeqCst)
}

// ---------------------------------------------------------------------------
// High-Resolution 1 ms Windows Timer RAII Guard
// ---------------------------------------------------------------------------
pub struct HighResTimerGuard;

impl HighResTimerGuard {
    pub fn enable() -> Self {
        unsafe {
            timeBeginPeriod(1);
        }
        Self
    }
}

impl Drop for HighResTimerGuard {
    fn drop(&mut self) {
        unsafe {
            timeEndPeriod(1);
        }
    }
}

// ---------------------------------------------------------------------------
// Port Discovery
// ---------------------------------------------------------------------------
#[derive(Debug, Clone)]
pub struct MidiPortInfo {
    pub id: u32,
    pub name: String,
}

fn wide_buf_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn list_midi_ports() -> (Vec<MidiPortInfo>, Vec<MidiPortInfo>) {
    let mut inputs = Vec::new();
    let mut outputs = Vec::new();
    unsafe {
        let num_in = midiInGetNumDevs();
        for id in 0..num_in {
            let mut caps: MidiInCapsW = zeroed();
            if midiInGetDevCapsW(id as usize, &mut caps, size_of::<MidiInCapsW>() as u32)
                == MMSYSERR_NOERROR
            {
                let name_arr = addr_of!(caps.sz_pname).read_unaligned();
                inputs.push(MidiPortInfo {
                    id,
                    name: wide_buf_to_string(&name_arr),
                });
            }
        }
        let num_out = midiOutGetNumDevs();
        for id in 0..num_out {
            let mut caps: MidiOutCapsW = zeroed();
            if midiOutGetDevCapsW(id as usize, &mut caps, size_of::<MidiOutCapsW>() as u32)
                == MMSYSERR_NOERROR
            {
                let name_arr = addr_of!(caps.sz_pname).read_unaligned();
                outputs.push(MidiPortInfo {
                    id,
                    name: wide_buf_to_string(&name_arr),
                });
            }
        }
    }
    (inputs, outputs)
}

pub fn find_sl_link_ports(
    in_filter: Option<&str>,
    out_filter: Option<&str>,
) -> (Option<MidiPortInfo>, Option<MidiPortInfo>) {
    let (inputs, outputs) = list_midi_ports();

    let find = |ports: &[MidiPortInfo], filter: Option<&str>, tokens: &[&str]| -> Option<MidiPortInfo> {
        if let Some(f) = filter {
            let needle = f.to_lowercase();
            return ports
                .iter()
                .find(|p| p.name.to_lowercase().contains(&needle))
                .cloned();
        }
        if let Some(p) = ports.iter().find(|p| {
            let nl = p.name.to_lowercase();
            tokens.iter().all(|t| nl.contains(t))
        }) {
            return Some(p.clone());
        }
        ports
            .iter()
            .find(|p| p.name.to_lowercase().contains("sl link"))
            .cloned()
    };

    let in_port = find(&inputs, in_filter, &["midiin3", "sl"]);
    let out_port = find(&outputs, out_filter, &["midiout3", "sl"]);
    (in_port, out_port)
}

// ---------------------------------------------------------------------------
// Bidirectional SysEx Link
// ---------------------------------------------------------------------------
struct CallbackContext {
    tx: Sender<Vec<u8>>,
    closing: AtomicBool,
}

extern "system" fn midi_in_callback(
    h_midi_in: HmidiIn,
    w_msg: u32,
    dw_instance: usize,
    dw_param1: usize,
    _dw_param2: usize,
) {
    if w_msg != MIM_LONGDATA || dw_instance == 0 || dw_param1 == 0 {
        if w_msg == MIM_CLOSE && dw_instance != 0 {
            let ctx = unsafe { &*(dw_instance as *const CallbackContext) };
            ctx.closing.store(true, Ordering::SeqCst);
        }
        return;
    }

    unsafe {
        let ctx = &*(dw_instance as *const CallbackContext);
        if ctx.closing.load(Ordering::SeqCst) {
            return;
        }
        let hdr_ptr = dw_param1 as *mut MidiHdr;
        let recorded = addr_of!((*hdr_ptr).dw_bytes_recorded).read_unaligned() as usize;
        let data_ptr = addr_of!((*hdr_ptr).lp_data).read_unaligned();
        if recorded > 0 && !data_ptr.is_null() {
            let slice = std::slice::from_raw_parts(data_ptr, recorded);
            let _ = ctx.tx.send(slice.to_vec());
        }
        if !ctx.closing.load(Ordering::SeqCst) {
            (*hdr_ptr).dw_bytes_recorded = 0;
            midiInAddBuffer(h_midi_in, hdr_ptr, size_of::<MidiHdr>() as u32);
        }
    }
}

pub struct MidiOpenError {
    pub code: u32,
    pub message: String,
}

pub struct WinMidiLink {
    h_in: HmidiIn,
    h_out: HmidiOut,
    rx: Receiver<Vec<u8>>,
    ctx: *mut CallbackContext,
    // Heap-pinned buffers & headers kept alive until Drop
    _buffers: Vec<Box<[u8; SYSEX_BUF_SIZE]>>,
    headers: Vec<Box<MidiHdr>>,
}

impl WinMidiLink {
    pub fn open(in_id: u32, out_id: u32) -> Result<Self, MidiOpenError> {
        let (tx, rx) = mpsc::channel();
        let ctx = Box::into_raw(Box::new(CallbackContext {
            tx,
            closing: AtomicBool::new(false),
        }));

        let mut h_in: HmidiIn = null_mut();
        let res_in = unsafe {
            midiInOpen(
                &mut h_in,
                in_id,
                midi_in_callback as MidiInProc as usize,
                ctx as usize,
                CALLBACK_FUNCTION,
            )
        };
        if res_in != MMSYSERR_NOERROR {
            unsafe {
                drop(Box::from_raw(ctx));
            }
            return Err(MidiOpenError {
                code: res_in,
                message: format!("midiInOpen({}) failed (code {})", in_id, res_in),
            });
        }

        let mut h_out: HmidiOut = null_mut();
        let res_out = unsafe { midiOutOpen(&mut h_out, out_id, 0, 0, 0) };
        if res_out != MMSYSERR_NOERROR {
            unsafe {
                midiInClose(h_in);
                drop(Box::from_raw(ctx));
            }
            return Err(MidiOpenError {
                code: res_out,
                message: format!("midiOutOpen({}) failed (code {})", out_id, res_out),
            });
        }

        let mut buffers = Vec::with_capacity(SYSEX_BUF_COUNT);
        let mut headers = Vec::with_capacity(SYSEX_BUF_COUNT);

        for _ in 0..SYSEX_BUF_COUNT {
            let mut buf = Box::new([0u8; SYSEX_BUF_SIZE]);
            let mut hdr = Box::new(unsafe { zeroed::<MidiHdr>() });
            hdr.lp_data = buf.as_mut_ptr();
            hdr.dw_buffer_length = SYSEX_BUF_SIZE as u32;
            hdr.dw_flags = 0;

            unsafe {
                midiInPrepareHeader(h_in, &mut *hdr, size_of::<MidiHdr>() as u32);
                midiInAddBuffer(h_in, &mut *hdr, size_of::<MidiHdr>() as u32);
            }
            buffers.push(buf);
            headers.push(hdr);
        }

        let res_start = unsafe { midiInStart(h_in) };
        if res_start != MMSYSERR_NOERROR {
            let link = Self {
                h_in,
                h_out,
                rx,
                ctx,
                _buffers: buffers,
                headers,
            };
            drop(link);
            return Err(MidiOpenError {
                code: res_start,
                message: format!("midiInStart failed (code {})", res_start),
            });
        }

        Ok(Self {
            h_in,
            h_out,
            rx,
            ctx,
            _buffers: buffers,
            headers,
        })
    }

    pub fn send_sysex(&self, data: &[u8]) -> Result<(), u32> {
        if data.is_empty() {
            return Ok(());
        }
        let mut local = data.to_vec();
        let mut hdr: MidiHdr = unsafe { zeroed() };
        hdr.lp_data = local.as_mut_ptr();
        hdr.dw_buffer_length = local.len() as u32;
        hdr.dw_flags = 0;

        unsafe {
            let p = midiOutPrepareHeader(self.h_out, &mut hdr, size_of::<MidiHdr>() as u32);
            if p != MMSYSERR_NOERROR {
                return Err(p);
            }
            let s = midiOutLongMsg(self.h_out, &mut hdr, size_of::<MidiHdr>() as u32);
            if s != MMSYSERR_NOERROR {
                let _ = midiOutUnprepareHeader(self.h_out, &mut hdr, size_of::<MidiHdr>() as u32);
                return Err(s);
            }

            // Wait until Windows' USB MIDI driver finishes reading `local` and sets MHDR_DONE.
            // Unpreparing/freeing `local` and `hdr` before MHDR_DONE causes buffer corruption
            // under heavy traffic (e.g. playing notes + live VU-meter SysEx updates).
            let start = Instant::now();
            loop {
                compiler_fence(Ordering::SeqCst);
                let flags = addr_of!(hdr.dw_flags).read_unaligned();
                if (flags & MHDR_DONE) != 0 {
                    break;
                }
                if start.elapsed() >= Duration::from_millis(80) {
                    // Driver stalled (e.g. USB unplug): force release before unpreparing stack header.
                    midiOutReset(self.h_out);
                    let _ =
                        midiOutUnprepareHeader(self.h_out, &mut hdr, size_of::<MidiHdr>() as u32);
                    return Err(MIDIERR_NOTREADY);
                }
                thread::yield_now();
            }

            let _ = midiOutUnprepareHeader(self.h_out, &mut hdr, size_of::<MidiHdr>() as u32);
        }
        Ok(())
    }

    pub fn drain_rx(&self) -> Vec<Vec<u8>> {
        let mut out = Vec::new();
        while let Ok(msg) = self.rx.try_recv() {
            out.push(msg);
        }
        out
    }

    pub fn is_closed(&self) -> bool {
        unsafe { (*self.ctx).closing.load(Ordering::SeqCst) }
    }
}

impl Drop for WinMidiLink {
    fn drop(&mut self) {
        unsafe {
            (*self.ctx).closing.store(true, Ordering::SeqCst);
            if !self.h_in.is_null() {
                midiInStop(self.h_in);
                midiInReset(self.h_in);
                for hdr in &mut self.headers {
                    midiInUnprepareHeader(self.h_in, &mut **hdr, size_of::<MidiHdr>() as u32);
                }
                midiInClose(self.h_in);
                self.h_in = null_mut();
            }
            if !self.h_out.is_null() {
                midiOutReset(self.h_out);
                midiOutClose(self.h_out);
                self.h_out = null_mut();
            }
            drop(Box::from_raw(self.ctx));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_winmm_struct_sizes_packed() {
        // Verify packed(1) sizes on 64-bit Windows:
        // MIDIHDR: 8+4+4+8+4+8+8+4+(8*8) = 112 bytes
        if size_of::<usize>() == 8 {
            assert_eq!(size_of::<MidiHdr>(), 112);
            // MIDIINCAPSW: 2+2+4+64+4 = 76 bytes
            assert_eq!(size_of::<MidiInCapsW>(), 76);
            // MIDIOUTCAPSW: 2+2+4+64+2+2+2+2+4 = 84 bytes
            assert_eq!(size_of::<MidiOutCapsW>(), 84);
        }
    }
}
