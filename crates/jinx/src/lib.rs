use std::ffi::{c_char, c_void, CStr, CString};
use std::ptr;

pub use jinx_sys::{
    JinxBuffer, JinxCoroutine, JinxGlobalParams, JinxLibrary, JinxRuntime, JinxScript, JinxValue,
    JinxValueType, JinxValueUnion,
};

#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    pub enable_logging: bool,
    pub log_symbols: bool,
    pub log_bytecode: bool,
    pub enable_debug_info: bool,
    pub max_instructions: u32,
    pub error_on_max_instructions: bool,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            enable_logging: true,
            log_symbols: false,
            log_bytecode: false,
            enable_debug_info: true,
            max_instructions: 2000,
            error_on_max_instructions: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Number(f64),
    Integer(i64),
    Bool(bool),
    String(String),
    Collection(Vec<Value>),
    CollectionIterator(Vec<Value>),
    Function(u64),
    Coroutine(*mut c_void),
    UserObject(*mut c_void),
    Buffer(Vec<u8>),
    Guid(String),
    ValType(u32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PerformanceStats {
    pub compilation_time_ns: u64,
    pub execution_time_ns: u64,
    pub perf_time_ns: u64,
    pub script_compilation_count: u64,
    pub script_execution_count: u64,
    pub script_completion_count: u64,
    pub instruction_count: u64,
}

impl From<jinx_sys::JinxPerformanceStats> for PerformanceStats {
    fn from(stats: jinx_sys::JinxPerformanceStats) -> Self {
        Self {
            compilation_time_ns: stats.compilation_time_ns,
            execution_time_ns: stats.execution_time_ns,
            perf_time_ns: stats.perf_time_ns,
            script_compilation_count: stats.script_compilation_count,
            script_execution_count: stats.script_execution_count,
            script_completion_count: stats.script_completion_count,
            instruction_count: stats.instruction_count,
        }
    }
}

#[derive(Clone)]
pub struct CompiledScript {
    raw: *mut JinxBuffer,
}

pub type NativeFunction = dyn Fn(&[Value]) -> Result<Value, String> + Send + Sync + 'static;

impl CompiledScript {
    /// # Safety
    /// The pointer must be valid for the lifetime of the returned script and must be
    /// owned by the caller, as this function does not take ownership of any other buffer.
    pub unsafe fn from_raw(raw: *mut JinxBuffer) -> Self {
        Self { raw }
    }

    pub fn as_raw(&self) -> *mut JinxBuffer {
        self.raw
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        if self.raw.is_null() {
            return Err("bytecode is unavailable".to_string());
        }

        let data = unsafe { jinx_sys::jinx_buffer_get_data(self.raw) };
        let len = unsafe { jinx_sys::jinx_buffer_get_size(self.raw) };
        if data.is_null() {
            return Ok(Vec::new());
        }

        Ok(unsafe { std::slice::from_raw_parts(data, len).to_vec() })
    }
}

impl Drop for CompiledScript {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { jinx_sys::jinx_buffer_destroy(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

#[derive(Clone)]
pub enum ScriptInput {
    Source(String),
    Bytecode(CompiledScript),
}

impl From<&str> for ScriptInput {
    fn from(value: &str) -> Self {
        Self::Source(value.to_string())
    }
}

impl From<String> for ScriptInput {
    fn from(value: String) -> Self {
        Self::Source(value)
    }
}

impl From<&String> for ScriptInput {
    fn from(value: &String) -> Self {
        Self::Source(value.clone())
    }
}

impl From<CompiledScript> for ScriptInput {
    fn from(value: CompiledScript) -> Self {
        Self::Bytecode(value)
    }
}

impl From<Value> for JinxValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Null => JinxValue {
                kind: JinxValueType::Null,
                value: JinxValueUnion { number: 0.0 },
            },
            Value::Number(n) => JinxValue {
                kind: JinxValueType::Number,
                value: JinxValueUnion { number: n },
            },
            Value::Integer(i) => JinxValue {
                kind: JinxValueType::Integer,
                value: JinxValueUnion { integer: i },
            },
            Value::Bool(b) => JinxValue {
                kind: JinxValueType::Boolean,
                value: JinxValueUnion { boolean: b },
            },
            Value::String(s) => {
                let c_string = CString::new(s).unwrap_or_else(|_| CString::new("").unwrap());
                let owned = c_string.into_raw();
                JinxValue {
                    kind: JinxValueType::String,
                    value: JinxValueUnion { string: owned },
                }
            }
            Value::Collection(items) => {
                let _ = items;
                JinxValue {
                    kind: JinxValueType::Collection,
                    value: JinxValueUnion {
                        ptr: ptr::null_mut(),
                    },
                }
            }
            Value::CollectionIterator(items) => {
                let _ = items;
                JinxValue {
                    kind: JinxValueType::CollectionIterator,
                    value: JinxValueUnion {
                        ptr: ptr::null_mut(),
                    },
                }
            }
            Value::Function(id) => JinxValue {
                kind: JinxValueType::Function,
                value: JinxValueUnion { integer: id as i64 },
            },
            Value::Coroutine(ptr_value) => JinxValue {
                kind: JinxValueType::Coroutine,
                value: JinxValueUnion { ptr: ptr_value },
            },
            Value::UserObject(ptr_value) => JinxValue {
                kind: JinxValueType::UserObject,
                value: JinxValueUnion { ptr: ptr_value },
            },
            Value::Buffer(bytes) => {
                let _ = bytes;
                JinxValue {
                    kind: JinxValueType::Buffer,
                    value: JinxValueUnion {
                        ptr: ptr::null_mut(),
                    },
                }
            }
            Value::Guid(guid) => {
                let mut raw_guid = [0u8; 16];
                let bytes = guid.as_bytes();
                let copy_len = bytes.len().min(raw_guid.len());
                raw_guid[..copy_len].copy_from_slice(&bytes[..copy_len]);
                JinxValue {
                    kind: JinxValueType::Guid,
                    value: JinxValueUnion { guid: raw_guid },
                }
            }
            Value::ValType(kind) => JinxValue {
                kind: JinxValueType::ValType,
                value: JinxValueUnion { value_type: kind },
            },
        }
    }
}

impl From<JinxValue> for Value {
    fn from(value: JinxValue) -> Self {
        unsafe {
            match value.kind {
                JinxValueType::Null => Value::Null,
                JinxValueType::Number => Value::Number(value.value.number),
                JinxValueType::Integer => Value::Integer(value.value.integer),
                JinxValueType::Boolean => Value::Bool(value.value.boolean),
                JinxValueType::String => {
                    let ptr = value.value.string;
                    if ptr.is_null() {
                        Value::String(String::new())
                    } else {
                        let string = CStr::from_ptr(ptr).to_string_lossy().into_owned();
                        jinx_sys::jinx_value_free(value);
                        Value::String(string)
                    }
                }
                JinxValueType::Collection => Value::Collection(Vec::new()),
                JinxValueType::CollectionIterator => Value::CollectionIterator(Vec::new()),
                JinxValueType::Function => Value::Function(value.value.integer as u64),
                JinxValueType::Coroutine => Value::Coroutine(value.value.ptr),
                JinxValueType::UserObject => Value::UserObject(value.value.ptr),
                JinxValueType::Buffer => Value::Buffer(Vec::new()),
                JinxValueType::Guid => {
                    let raw = value.value.guid;
                    let bytes: Vec<u8> = raw.to_vec();
                    let string = String::from_utf8_lossy(&bytes)
                        .trim_end_matches('\0')
                        .to_string();
                    Value::Guid(string)
                }
                JinxValueType::ValType => Value::ValType(value.value.value_type),
            }
        }
    }
}

pub struct Runtime {
    raw: *mut JinxRuntime,
}

impl Runtime {
    pub fn new() -> Result<Self, String> {
        Self::with_config(RuntimeConfig::default())
    }

    pub fn with_config(config: RuntimeConfig) -> Result<Self, String> {
        let native = JinxGlobalParams {
            enable_logging: config.enable_logging,
            log_symbols: config.log_symbols,
            log_bytecode: config.log_bytecode,
            enable_debug_info: config.enable_debug_info,
            max_instructions: config.max_instructions,
            error_on_max_instructions: config.error_on_max_instructions,
        };

        let raw = unsafe { jinx_sys::jinx_runtime_create_with_config(&native) };
        if raw.is_null() {
            Err("failed to create Jinx runtime".to_string())
        } else {
            Ok(Self { raw })
        }
    }

    pub fn library(&self, name: &str) -> Result<Library, String> {
        let name =
            CString::new(name).map_err(|_| "library name contains interior NUL".to_string())?;
        let raw = unsafe { jinx_sys::jinx_runtime_get_library(self.raw, name.as_ptr()) };
        if raw.is_null() {
            Err("failed to get or create library".to_string())
        } else {
            Ok(Library { raw })
        }
    }

    fn library_ptrs(libraries: &[String]) -> Result<(Vec<CString>, Vec<*const c_char>), String> {
        let owned: Result<Vec<CString>, String> = libraries
            .iter()
            .map(|name| {
                CString::new(name.as_str())
                    .map_err(|_| "library name contains an interior NUL byte".to_string())
            })
            .collect();
        let owned = owned?;
        let ptrs: Vec<*const c_char> = owned.iter().map(|name| name.as_ptr()).collect();
        Ok((owned, ptrs))
    }

    pub fn compile(&self, source: &str, name: &str) -> Result<CompiledScript, String> {
        self.compile_with_libraries(source, name, &[])
    }

    pub fn compile_with_libraries(
        &self,
        source: &str,
        name: &str,
        libraries: &[String],
    ) -> Result<CompiledScript, String> {
        let source = CString::new(source)
            .map_err(|_| "script source contains an interior NUL byte".to_string())?;
        let name = CString::new(name)
            .map_err(|_| "script name contains an interior NUL byte".to_string())?;
        let (_, ptrs) = Self::library_ptrs(libraries)?;
        let raw = unsafe {
            jinx_sys::jinx_runtime_compile_with_libraries(
                self.raw,
                source.as_ptr(),
                name.as_ptr(),
                if ptrs.is_empty() {
                    ptr::null()
                } else {
                    ptrs.as_ptr()
                },
                ptrs.len(),
            )
        };
        if raw.is_null() {
            Err("failed to compile script".to_string())
        } else {
            Ok(CompiledScript { raw })
        }
    }

    /// # Safety
    /// The caller must ensure that the bytecode pointer is valid, owned by the runtime,
    /// and not aliased by another live script or buffer.
    pub unsafe fn create_script(
        &self,
        bytecode: CompiledScript,
        user_context: *mut c_void,
    ) -> Result<Script, String> {
        let bytecode_ptr = bytecode.as_raw();
        let raw = jinx_sys::jinx_runtime_create_script(self.raw, bytecode_ptr, user_context);
        if raw.is_null() {
            Err("failed to create script from compiled bytecode".to_string())
        } else {
            Ok(Script {
                raw,
                name: String::new(),
            })
        }
    }

    pub fn execute<T>(&self, source: T) -> Result<Script, String>
    where
        T: Into<ScriptInput>,
    {
        self.execute_with_name(source, "")
    }

    pub fn execute_with_libraries<T>(
        &self,
        source: T,
        libraries: &[String],
    ) -> Result<Script, String>
    where
        T: Into<ScriptInput>,
    {
        self.execute_with_name_and_libraries(source, "", libraries)
    }

    pub fn execute_with_name<T>(&self, source: T, name: &str) -> Result<Script, String>
    where
        T: Into<ScriptInput>,
    {
        self.execute_with_name_and_libraries(source, name, &[])
    }

    pub fn execute_with_name_and_libraries<T>(
        &self,
        source: T,
        name: &str,
        libraries: &[String],
    ) -> Result<Script, String>
    where
        T: Into<ScriptInput>,
    {
        match source.into() {
            ScriptInput::Source(source) => {
                let source = CString::new(source)
                    .map_err(|_| "script source contains an interior NUL byte".to_string())?;
                let name = CString::new(name)
                    .map_err(|_| "script name contains an interior NUL byte".to_string())?;
                let (_, ptrs) = Self::library_ptrs(libraries)?;
                let raw = unsafe {
                    jinx_sys::jinx_runtime_execute_with_libraries(
                        self.raw,
                        source.as_ptr(),
                        name.as_ptr(),
                        if ptrs.is_empty() {
                            ptr::null()
                        } else {
                            ptrs.as_ptr()
                        },
                        ptrs.len(),
                    )
                };
                if raw.is_null() {
                    Err("failed to compile or start script".to_string())
                } else {
                    Ok(Script {
                        raw,
                        name: name.to_string_lossy().into_owned(),
                    })
                }
            }
            ScriptInput::Bytecode(bytecode) => {
                let mut script = unsafe { self.create_script(bytecode, ptr::null_mut())? };
                if !name.is_empty() {
                    script.name = name.to_string();
                }
                Ok(script)
            }
        }
    }

    pub fn script_performance_stats(&self, reset_stats: bool) -> Result<PerformanceStats, String> {
        let mut stats = jinx_sys::JinxPerformanceStats {
            compilation_time_ns: 0,
            execution_time_ns: 0,
            perf_time_ns: 0,
            script_compilation_count: 0,
            script_execution_count: 0,
            script_completion_count: 0,
            instruction_count: 0,
        };

        unsafe {
            jinx_sys::jinx_runtime_get_script_performance_stats(self.raw, reset_stats, &mut stats);
        }

        Ok(PerformanceStats::from(stats))
    }

    pub fn strip_debug_info(&self, bytecode: CompiledScript) -> Result<CompiledScript, String> {
        let raw = unsafe { jinx_sys::jinx_runtime_strip_debug_info(self.raw, bytecode.raw) };
        if raw.is_null() {
            Err("failed to strip debug info".to_string())
        } else {
            Ok(CompiledScript { raw })
        }
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { jinx_sys::jinx_runtime_destroy(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

pub struct Library {
    raw: *mut JinxLibrary,
}

impl Library {
    pub fn register_function<F>(&self, name: &str, callback: F) -> Result<(), String>
    where
        F: Fn(&[Value]) -> Result<Value, String> + Send + Sync + 'static,
    {
        let name =
            CString::new(name).map_err(|_| "function name contains interior NUL".to_string())?;
        let boxed: Box<NativeFunction> = Box::new(callback);
        let user_data = Box::into_raw(Box::new(boxed));
        let ok = unsafe {
            jinx_sys::jinx_library_register_function(
                self.raw,
                name.as_ptr(),
                trampoline,
                user_data.cast::<c_void>(),
            )
        };

        if !ok {
            unsafe {
                let _ = Box::from_raw(user_data);
            }
            return Err("failed to register native function".to_string());
        }

        Ok(())
    }

    pub fn register_property(
        &self,
        name: &str,
        value: Value,
        read_only: bool,
    ) -> Result<(), String> {
        let name =
            CString::new(name).map_err(|_| "property name contains interior NUL".to_string())?;
        let ok = unsafe {
            jinx_sys::jinx_library_register_property(
                self.raw,
                name.as_ptr(),
                value.into(),
                read_only,
            )
        };

        if ok {
            Ok(())
        } else {
            Err("failed to register property".to_string())
        }
    }

    pub fn get_property(&self, name: &str) -> Result<Value, String> {
        let name =
            CString::new(name).map_err(|_| "property name contains interior NUL".to_string())?;
        let value = unsafe { jinx_sys::jinx_library_get_property(self.raw, name.as_ptr()) };
        Ok(Value::from(value))
    }

    pub fn set_property(&self, name: &str, value: Value) -> Result<(), String> {
        let name =
            CString::new(name).map_err(|_| "property name contains interior NUL".to_string())?;
        unsafe { jinx_sys::jinx_library_set_property(self.raw, name.as_ptr(), value.into()) };
        Ok(())
    }
}

impl Drop for Library {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { jinx_sys::jinx_library_destroy(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

unsafe extern "C" fn trampoline(
    args: *const jinx_sys::JinxValue,
    arg_count: usize,
    user_data: *mut c_void,
) -> jinx_sys::JinxValue {
    let callback = &*(user_data as *mut Box<NativeFunction>);
    let slice = if args.is_null() || arg_count == 0 {
        &[]
    } else {
        std::slice::from_raw_parts(args, arg_count)
    };
    let values: Vec<Value> = slice
        .iter()
        .map(|candidate| Value::from(*candidate))
        .collect();
    let out = callback(&values);
    match out {
        Ok(value) => value.into(),
        Err(_) => Value::Null.into(),
    }
}

pub struct Script {
    raw: *mut JinxScript,
    name: String,
}

pub struct Coroutine {
    raw: *mut JinxCoroutine,
}

impl Coroutine {
    pub fn is_finished(&self) -> bool {
        if self.raw.is_null() {
            return true;
        }
        unsafe { jinx_sys::jinx_coroutine_is_finished(self.raw) }
    }

    pub fn return_value(&self) -> Result<Value, String> {
        if self.raw.is_null() {
            return Err("coroutine is unavailable".to_string());
        }
        let value = unsafe { jinx_sys::jinx_coroutine_get_return_value(self.raw) };
        Ok(Value::from(value))
    }
}

impl Drop for Coroutine {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { jinx_sys::jinx_coroutine_destroy(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

impl Script {
    pub fn name(&self) -> Result<String, String> {
        if !self.name.is_empty() {
            return Ok(self.name.clone());
        }

        let raw = unsafe { jinx_sys::jinx_script_get_name(self.raw) };
        if raw.is_null() {
            return Err("script name is unavailable".to_string());
        }

        let name = unsafe { CStr::from_ptr(raw).to_string_lossy().into_owned() };
        unsafe { jinx_sys::jinx_string_free(raw) };
        Ok(name)
    }

    pub fn library(&self) -> Result<Library, String> {
        let raw = unsafe { jinx_sys::jinx_script_get_library(self.raw) };
        if raw.is_null() {
            Err("failed to get script library".to_string())
        } else {
            Ok(Library { raw })
        }
    }

    pub fn user_context_ptr(&self) -> *mut c_void {
        unsafe { jinx_sys::jinx_script_get_user_context(self.raw) }
    }

    pub fn execute(&mut self) -> Result<(), String> {
        if self.raw.is_null() {
            return Err("script is unavailable".to_string());
        }

        let ok = unsafe { jinx_sys::jinx_script_execute(self.raw) };
        if ok {
            Ok(())
        } else {
            Err("script execution failed".to_string())
        }
    }

    pub fn is_finished(&self) -> bool {
        if self.raw.is_null() {
            return true;
        }

        unsafe { jinx_sys::jinx_script_is_finished(self.raw) }
    }

    pub fn run_to_completion(&mut self) -> Result<(), String> {
        while !self.is_finished() {
            self.execute()?;
        }
        Ok(())
    }

    pub fn get_variable(&self, name: &str) -> Result<Value, String> {
        let name =
            CString::new(name).map_err(|_| "variable name contains interior NUL".to_string())?;
        let value = unsafe { jinx_sys::jinx_script_get_variable(self.raw, name.as_ptr()) };
        Ok(Value::from(value))
    }

    pub fn set_variable(&self, name: &str, value: Value) -> Result<(), String> {
        let name =
            CString::new(name).map_err(|_| "variable name contains interior NUL".to_string())?;
        unsafe { jinx_sys::jinx_script_set_variable(self.raw, name.as_ptr(), value.into()) };
        Ok(())
    }

    pub fn call_function(&mut self, name: &str, args: &[Value]) -> Result<Value, String> {
        let name =
            CString::new(name).map_err(|_| "function name contains interior NUL".to_string())?;
        let raw: Vec<JinxValue> = args.iter().cloned().map(JinxValue::from).collect();
        let output = unsafe {
            jinx_sys::jinx_script_call_function(
                self.raw,
                name.as_ptr(),
                if raw.is_empty() {
                    ptr::null()
                } else {
                    raw.as_ptr()
                },
                raw.len(),
            )
        };
        Ok(Value::from(output))
    }

    pub fn call_async_function(&mut self, name: &str, args: &[Value]) -> Result<Coroutine, String> {
        let name =
            CString::new(name).map_err(|_| "function name contains interior NUL".to_string())?;
        let raw: Vec<JinxValue> = args.iter().cloned().map(JinxValue::from).collect();
        let coroutine = unsafe {
            jinx_sys::jinx_script_call_async_function(
                self.raw,
                name.as_ptr(),
                if raw.is_empty() {
                    ptr::null()
                } else {
                    raw.as_ptr()
                },
                raw.len(),
            )
        };
        if coroutine.is_null() {
            Err("failed to start coroutine".to_string())
        } else {
            Ok(Coroutine { raw: coroutine })
        }
    }
}

impl Drop for Script {
    fn drop(&mut self) {
        if !self.raw.is_null() {
            unsafe { jinx_sys::jinx_script_destroy(self.raw) };
            self.raw = ptr::null_mut();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Runtime, RuntimeConfig, Value};

    #[test]
    fn runtime_executes_script() {
        let runtime = Runtime::with_config(RuntimeConfig {
            enable_logging: true,
            ..RuntimeConfig::default()
        })
        .unwrap();
        let mut script = runtime
            .execute("import core\nwrite line \"hello from rust\"\n")
            .unwrap();
        script.run_to_completion().unwrap();
    }

    #[test]
    fn native_function_can_be_registered_and_called() {
        let runtime = Runtime::new().unwrap();
        let library = runtime.library("rust_mod").unwrap();
        library
            .register_function("add {} and {}", |args: &[Value]| {
                let left = match &args[0] {
                    Value::Integer(v) => *v,
                    _ => return Err("expected int".to_string()),
                };
                let right = match &args[1] {
                    Value::Integer(v) => *v,
                    _ => return Err("expected int".to_string()),
                };
                Ok(Value::Integer(left + right))
            })
            .unwrap();

        let mut script = runtime
            .execute("import rust_mod\nset a to add 10 and 32\n")
            .unwrap();
        script.run_to_completion().unwrap();
        assert_eq!(script.get_variable("a").unwrap(), Value::Integer(42));
    }

    #[test]
    fn named_script_metadata_is_exposed() {
        let runtime = Runtime::new().unwrap();
        let mut script = runtime
            .execute_with_name("import core\nset a to 7\n", "demo-script")
            .unwrap();

        assert_eq!(script.name().unwrap(), "demo-script");
        assert!(script.library().is_ok());
        assert_eq!(script.get_variable("a").unwrap(), Value::Integer(7));
        script.run_to_completion().unwrap();
    }

    #[test]
    fn library_properties_can_be_registered_and_read_back() {
        let runtime = Runtime::new().unwrap();
        let library = runtime.library("property_mod").unwrap();

        library
            .register_property("answer", Value::Integer(42), false)
            .unwrap();
        assert_eq!(library.get_property("answer").unwrap(), Value::Integer(42));

        library.set_property("answer", Value::Integer(99)).unwrap();
        assert_eq!(library.get_property("answer").unwrap(), Value::Integer(99));
    }

    #[test]
    fn script_can_call_library_function_from_rust() {
        let runtime = Runtime::new().unwrap();
        let library = runtime.library("").unwrap();
        library
            .register_function("add {} and {}", |args: &[Value]| {
                let left = match &args[0] {
                    Value::Integer(v) => *v,
                    _ => return Err("expected int".to_string()),
                };
                let right = match &args[1] {
                    Value::Integer(v) => *v,
                    _ => return Err("expected int".to_string()),
                };
                Ok(Value::Integer(left + right))
            })
            .unwrap();

        let mut script = runtime.execute("set a to 11\n").unwrap();
        let output = script
            .call_function("add {} and {}", &[Value::Integer(10), Value::Integer(32)])
            .unwrap();
        assert_eq!(output, Value::Integer(42));
    }

    #[test]
    fn runtime_exposes_compile_and_create_script_abi() {
        use std::ffi::CString;
        use std::ptr;

        let runtime = unsafe { jinx_sys::jinx_runtime_create() };
        assert!(!runtime.is_null());

        let source = CString::new("set answer to 7\n").unwrap();
        let bytecode = unsafe {
            jinx_sys::jinx_runtime_compile(runtime, source.as_ptr(), ptr::null(), ptr::null(), 0)
        };
        assert!(!bytecode.is_null());

        let script =
            unsafe { jinx_sys::jinx_runtime_create_script(runtime, bytecode, ptr::null_mut()) };
        assert!(!script.is_null());

        assert!(unsafe { jinx_sys::jinx_script_execute(script) });

        let value = unsafe {
            jinx_sys::jinx_script_get_variable(script, CString::new("answer").unwrap().as_ptr())
        };
        match value.kind {
            jinx_sys::JinxValueType::Integer => unsafe { assert_eq!(value.value.integer, 7) },
            other => panic!("expected integer answer, got {other:?}"),
        }

        unsafe {
            jinx_sys::jinx_script_destroy(script);
            jinx_sys::jinx_buffer_destroy(bytecode);
            jinx_sys::jinx_runtime_destroy(runtime);
        }
    }

    #[test]
    fn runtime_exposes_compile_and_create_script_in_safe_api() {
        use std::ptr;

        let runtime = Runtime::new().unwrap();
        let bytecode = runtime
            .compile("set answer to 9\n", "safe-api-script")
            .unwrap();
        let mut script = unsafe { runtime.create_script(bytecode, ptr::null_mut()).unwrap() };

        script.execute().unwrap();
        assert_eq!(script.get_variable("answer").unwrap(), Value::Integer(9));

        let performance = runtime.script_performance_stats(false).unwrap();
        assert!(performance.script_compilation_count >= 1);
        assert!(performance.script_execution_count >= 1);

        let bytecode = runtime
            .compile("set answer to 9\n", "safe-api-script")
            .unwrap();
        let mut script_from_bytecode = runtime
            .execute_with_name(bytecode, "compiled-bytecode")
            .unwrap();
        script_from_bytecode.execute().unwrap();
        assert_eq!(
            script_from_bytecode.get_variable("answer").unwrap(),
            Value::Integer(9)
        );
    }

    #[test]
    fn runtime_supports_compile_and_execute_with_libraries() {
        let runtime = Runtime::new().unwrap();
        let libraries = vec!["core".to_string()];

        let bytecode = runtime
            .compile_with_libraries("set answer to 15\n", "import-script", &libraries)
            .unwrap();
        let mut script = unsafe {
            runtime
                .create_script(bytecode, std::ptr::null_mut())
                .unwrap()
        };
        script.execute().unwrap();
        assert_eq!(script.get_variable("answer").unwrap(), Value::Integer(15));

        let mut script_from_source = runtime
            .execute_with_name_and_libraries("set answer to 21\n", "source-script", &libraries)
            .unwrap();
        script_from_source.execute().unwrap();
        assert_eq!(
            script_from_source.get_variable("answer").unwrap(),
            Value::Integer(21)
        );
    }
}
