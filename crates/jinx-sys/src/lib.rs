#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use std::ffi::{c_char, c_void};

#[repr(C)]
pub struct JinxRuntime {
    _private: [u8; 0],
}

#[repr(C)]
pub struct JinxLibrary {
    _private: [u8; 0],
}

#[repr(C)]
pub struct JinxScript {
    _private: [u8; 0],
}

#[repr(C)]
pub struct JinxCoroutine {
    _private: [u8; 0],
}

#[repr(C)]
pub struct JinxBuffer {
    _private: [u8; 0],
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct JinxGlobalParams {
    pub enable_logging: bool,
    pub log_symbols: bool,
    pub log_bytecode: bool,
    pub enable_debug_info: bool,
    pub max_instructions: u32,
    pub error_on_max_instructions: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub enum JinxValueType {
    Null = 0,
    Number = 1,
    Integer = 2,
    Boolean = 3,
    String = 4,
    Collection = 5,
    CollectionIterator = 6,
    Function = 7,
    Coroutine = 8,
    UserObject = 9,
    Buffer = 10,
    Guid = 11,
    ValType = 12,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub union JinxValueUnion {
    pub number: f64,
    pub integer: i64,
    pub boolean: bool,
    pub string: *mut c_char,
    pub ptr: *mut c_void,
    pub guid: [u8; 16],
    pub value_type: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JinxValue {
    pub kind: JinxValueType,
    pub value: JinxValueUnion,
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct JinxPerformanceStats {
    pub compilation_time_ns: u64,
    pub execution_time_ns: u64,
    pub perf_time_ns: u64,
    pub script_compilation_count: u64,
    pub script_execution_count: u64,
    pub script_completion_count: u64,
    pub instruction_count: u64,
}

pub type JinxRustCallback =
    unsafe extern "C" fn(args: *const JinxValue, count: usize, user_data: *mut c_void) -> JinxValue;

extern "C" {
    pub fn jinx_value_free(value: JinxValue);
    pub fn jinx_string_free(text: *mut c_char);
    pub fn jinx_buffer_destroy(buffer: *mut JinxBuffer);
    pub fn jinx_buffer_get_data(buffer: *const JinxBuffer) -> *const u8;
    pub fn jinx_buffer_get_size(buffer: *const JinxBuffer) -> usize;
    pub fn jinx_buffer_from_bytes(data: *const u8, length: usize) -> *mut JinxBuffer;

    pub fn jinx_runtime_create() -> *mut JinxRuntime;
    pub fn jinx_runtime_create_with_config(config: *const JinxGlobalParams) -> *mut JinxRuntime;
    pub fn jinx_runtime_destroy(runtime: *mut JinxRuntime);
    pub fn jinx_runtime_compile(
        runtime: *mut JinxRuntime,
        script_text: *const c_char,
        name: *const c_char,
        libraries: *const *const c_char,
        library_count: usize,
    ) -> *mut JinxBuffer;
    pub fn jinx_runtime_compile_with_libraries(
        runtime: *mut JinxRuntime,
        script_text: *const c_char,
        name: *const c_char,
        libraries: *const *const c_char,
        library_count: usize,
    ) -> *mut JinxBuffer;
    pub fn jinx_runtime_create_script(
        runtime: *mut JinxRuntime,
        bytecode: *mut JinxBuffer,
        user_context: *mut c_void,
    ) -> *mut JinxScript;
    pub fn jinx_runtime_execute(
        runtime: *mut JinxRuntime,
        script_text: *const c_char,
        name: *const c_char,
    ) -> *mut JinxScript;
    pub fn jinx_runtime_execute_with_libraries(
        runtime: *mut JinxRuntime,
        script_text: *const c_char,
        name: *const c_char,
        libraries: *const *const c_char,
        library_count: usize,
    ) -> *mut JinxScript;
    pub fn jinx_runtime_get_library(
        runtime: *mut JinxRuntime,
        name: *const c_char,
    ) -> *mut JinxLibrary;
    pub fn jinx_runtime_get_script_performance_stats(
        runtime: *mut JinxRuntime,
        reset_stats: bool,
        stats: *mut JinxPerformanceStats,
    );
    pub fn jinx_runtime_strip_debug_info(
        runtime: *const JinxRuntime,
        bytecode: *const JinxBuffer,
    ) -> *mut JinxBuffer;

    pub fn jinx_library_destroy(library: *mut JinxLibrary);
    pub fn jinx_library_register_function(
        library: *mut JinxLibrary,
        name: *const c_char,
        callback: JinxRustCallback,
        user_data: *mut c_void,
    ) -> bool;
    pub fn jinx_library_register_property(
        library: *mut JinxLibrary,
        name: *const c_char,
        value: JinxValue,
        read_only: bool,
    ) -> bool;
    pub fn jinx_library_get_property(library: *const JinxLibrary, name: *const c_char)
        -> JinxValue;
    pub fn jinx_library_set_property(
        library: *mut JinxLibrary,
        name: *const c_char,
        value: JinxValue,
    );

    pub fn jinx_script_execute(script: *mut JinxScript) -> bool;
    pub fn jinx_script_is_finished(script: *const JinxScript) -> bool;
    pub fn jinx_script_destroy(script: *mut JinxScript);
    pub fn jinx_script_get_name(script: *const JinxScript) -> *mut c_char;
    pub fn jinx_script_get_user_context(script: *const JinxScript) -> *mut c_void;
    pub fn jinx_script_get_library(script: *const JinxScript) -> *mut JinxLibrary;
    pub fn jinx_script_get_variable(script: *const JinxScript, name: *const c_char) -> JinxValue;
    pub fn jinx_script_set_variable(script: *mut JinxScript, name: *const c_char, value: JinxValue);
    pub fn jinx_script_call_function(
        script: *mut JinxScript,
        name: *const c_char,
        args: *const JinxValue,
        count: usize,
    ) -> JinxValue;
    pub fn jinx_script_call_async_function(
        script: *mut JinxScript,
        name: *const c_char,
        args: *const JinxValue,
        count: usize,
    ) -> *mut JinxCoroutine;
    pub fn jinx_coroutine_is_finished(coroutine: *const JinxCoroutine) -> bool;
    pub fn jinx_coroutine_get_return_value(coroutine: *const JinxCoroutine) -> JinxValue;
    pub fn jinx_coroutine_destroy(coroutine: *mut JinxCoroutine);
}
