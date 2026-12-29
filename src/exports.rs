use std::ffi::{c_char, c_void};

const IJL_OK: i32 = 0;

#[repr(C)]
pub struct IJLibVersion {
    major: i32,
    minor: i32,
    build: i32,
    name: *const c_char,
    version: *const c_char,
    internal_version: *const c_char,
    build_date: *const c_char,
    call_conv: *const c_char,
}

// SAFETY: `IJLibVersion` only holds immutable pointers to static NUL-terminated strings.
unsafe impl Sync for IJLibVersion {}

static VERSION: IJLibVersion = IJLibVersion {
    major: 1,
    minor: 5,
    build: 1,
    name: c"ijl15.dll".as_ptr(),
    version: c"1.51".as_ptr(),
    internal_version: c"1,51,12,44".as_ptr(),
    build_date: c"2026".as_ptr(),
    call_conv: c"stdcall".as_ptr(),
};

#[unsafe(no_mangle)]
pub extern "system" fn ijlGetLibVersion() -> *const IJLibVersion {
    &raw const VERSION
}

#[unsafe(no_mangle)]
pub extern "system" fn ijlInit(_jcprops: *mut c_void) -> i32 {
    IJL_OK
}

#[unsafe(no_mangle)]
pub extern "system" fn ijlFree(_jcprops: *mut c_void) -> i32 {
    IJL_OK
}

#[unsafe(no_mangle)]
pub extern "system" fn ijlRead(_jcprops: *mut c_void, _iotype: i32) -> i32 {
    IJL_OK
}

#[unsafe(no_mangle)]
pub extern "system" fn ijlWrite(_jcprops: *mut c_void, _iotype: i32) -> i32 {
    IJL_OK
}

#[unsafe(no_mangle)]
pub extern "system" fn ijlErrorStr(_code: i32) -> *const c_char {
    c"IJL_OK".as_ptr()
}
