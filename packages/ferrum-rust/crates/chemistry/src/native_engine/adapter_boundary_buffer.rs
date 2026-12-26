//! Adapter-owned buffer validation, copying, and deterministic release.

use std::ptr::NonNull;

use super::{AdapterError, BufferFreeFn};
use crate::FERRUM_CHEM_MAX_RESPONSE_BYTES;

/// Layout-compatible representation of the current ABI's `ferrum_chem_owned_buffer`.
///
/// This type stays inside the boundary so safe callers cannot manufacture a foreign
/// allocation or bypass its matching adapter release function.
#[repr(C)]
#[derive(Debug)]
pub(super) struct FerrumChemOwnedBuffer {
    pub(super) data: *mut u8,
    pub(super) len: u64,
}

/// Owns one adapter allocation until it is copied and released.
#[derive(Debug)]
pub(super) struct OutputBuffer {
    native: FerrumChemOwnedBuffer,
    pointer: Option<NonNull<u8>>,
    length: usize,
    buffer_free: BufferFreeFn,
    released: bool,
}

impl OutputBuffer {
    /// Validates an adapter-owned result before any foreign memory is read.
    pub(super) fn new(
        mut native: FerrumChemOwnedBuffer,
        buffer_free: BufferFreeFn,
    ) -> Result<Self, AdapterError> {
        let (pointer, length) = match validate_native_buffer(&native) {
            Ok(validated) => validated,
            Err(error) => {
                release_native(&mut native, buffer_free)?;
                return Err(error);
            }
        };
        Ok(Self {
            native,
            pointer,
            length,
            buffer_free,
            released: false,
        })
    }

    /// Copies validated foreign bytes into an owned Rust allocation and releases them.
    fn into_vec(mut self) -> Result<Vec<u8>, AdapterError> {
        let Some(pointer) = self.pointer else {
            self.release()?;
            return Ok(Vec::new());
        };
        // SAFETY: the trusted adapter transfers a single allocation containing
        // `length` initialized bytes, with no concurrent writer. `new` checked
        // the non-null pointer and bounded the length below `isize::MAX` on the
        // supported targets. Alignment for `u8` is one. The slice ends with the
        // copy while the allocation and its owning library are still live.
        let output = unsafe { std::slice::from_raw_parts(pointer.as_ptr(), self.length) }.to_vec();
        self.release()?;
        Ok(output)
    }

    fn release(&mut self) -> Result<(), AdapterError> {
        if self.released {
            return Ok(());
        }
        self.released = true;
        release_native(&mut self.native, self.buffer_free)
    }
}

impl Drop for OutputBuffer {
    fn drop(&mut self) {
        let _ = self.release();
    }
}

/// Turns a completed ABI call into owned Rust bytes.
pub(super) fn finish_call(
    status: u32,
    native: FerrumChemOwnedBuffer,
    buffer_free: BufferFreeFn,
) -> Result<Vec<u8>, AdapterError> {
    let mut output = OutputBuffer::new(native, buffer_free)?;
    if status != 0 {
        output.release()?;
        return Err(AdapterError::NativeStatus { status });
    }
    output.into_vec()
}

fn validate_native_buffer(
    native: &FerrumChemOwnedBuffer,
) -> Result<(Option<NonNull<u8>>, usize), AdapterError> {
    let pointer = NonNull::new(native.data);
    let length = checked_length(native.len)?;
    if pointer.is_none() && length != 0 {
        return Err(AdapterError::NullBuffer { length: native.len });
    }
    Ok((pointer, length))
}

fn release_native(
    native: &mut FerrumChemOwnedBuffer,
    buffer_free: BufferFreeFn,
) -> Result<(), AdapterError> {
    // SAFETY: `native` is the exclusive writable `repr(C)` owner for a response
    // from the still-loaded adapter. The release callback from that same
    // adapter accepts an empty owner, or frees its allocation using the matching
    // allocator, then clears both fields. No borrowed bytes survive this call.
    // The rejection path releases once and `OutputBuffer` tracks release for all
    // other paths, including drop.
    unsafe { buffer_free(native) };
    if native.data.is_null() && native.len == 0 {
        Ok(())
    } else {
        *native = FerrumChemOwnedBuffer {
            data: std::ptr::null_mut(),
            len: 0,
        };
        Err(AdapterError::BufferFreeDidNotClear)
    }
}

pub(super) fn checked_length(length: u64) -> Result<usize, AdapterError> {
    let maximum = u64::try_from(FERRUM_CHEM_MAX_RESPONSE_BYTES)
        .expect("adapter response limit fits the foreign ABI length");
    if length > maximum {
        return Err(AdapterError::ResponseTooLarge { length, maximum });
    }
    usize::try_from(length).map_err(|_| AdapterError::BufferTooLarge { length })
}
