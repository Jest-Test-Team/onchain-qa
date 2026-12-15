//! WebAssembly exports: a JSON-in / JSON-out ABI.
//!
//! The host writes the operation name and the JSON input into guest memory with `oqa_alloc`,
//! calls `oqa_call(op_ptr, op_len, in_ptr, in_len)`, reads the response from the packed
//! `(ptr << 32) | len` result, and releases every buffer with `oqa_free`.
//! Operations are listed in `onchain_qa_core::api`.

#[unsafe(no_mangle)]
pub extern "C" fn oqa_alloc(len: u32) -> u32 {
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr as u32
}

/// # Safety
/// `ptr`/`len` must come from `oqa_alloc` or an `oqa_call` result, and be freed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oqa_free(ptr: u32, len: u32) {
    if ptr != 0 {
        drop(unsafe { Vec::from_raw_parts(ptr as *mut u8, 0, len as usize) });
    }
}

/// # Safety
/// Both buffers must be valid guest memory written by the host.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn oqa_call(op_ptr: u32, op_len: u32, in_ptr: u32, in_len: u32) -> u64 {
    let op = unsafe { std::slice::from_raw_parts(op_ptr as *const u8, op_len as usize) };
    let input = unsafe { std::slice::from_raw_parts(in_ptr as *const u8, in_len as usize) };
    let mut out = onchain_qa_core::api::dispatch(std::str::from_utf8(op).unwrap_or(""), input);
    out.shrink_to_fit();
    let (ptr, len) = (out.as_mut_ptr() as u64, out.len() as u64);
    std::mem::forget(out);
    (ptr << 32) | len
}
