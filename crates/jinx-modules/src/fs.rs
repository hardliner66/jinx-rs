use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use jinx::{Library, Runtime, Value};

struct FileHandle {
    path: String,
    file: Option<File>,
}

impl FileHandle {
    fn open(path: &str) -> Result<Self, String> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)
            .map_err(|err| format!("failed to open file '{}': {}", path, err))?;

        Ok(Self {
            path: path.to_string(),
            file: Some(file),
        })
    }

    fn create(path: &str) -> Result<Self, String> {
        let file = File::create(path)
            .map_err(|err| format!("failed to create file '{}': {}", path, err))?;

        Ok(Self {
            path: path.to_string(),
            file: Some(file),
        })
    }

    fn read_all(&mut self) -> Result<String, String> {
        let mut buffer = String::new();
        if let Some(file) = &mut self.file {
            file.seek(SeekFrom::Start(0))
                .map_err(|err| format!("failed to seek '{}': {}", self.path, err))?;
            file.read_to_string(&mut buffer)
                .map_err(|err| format!("failed to read '{}': {}", self.path, err))?;
            return Ok(buffer);
        }

        fs::read_to_string(&self.path)
            .map_err(|err| format!("failed to read '{}': {}", self.path, err))
    }

    fn write_all(&mut self, contents: &str) -> Result<(), String> {
        if let Some(file) = &mut self.file {
            file.seek(SeekFrom::Start(0))
                .map_err(|err| format!("failed to seek '{}': {}", self.path, err))?;
            file.set_len(0)
                .map_err(|err| format!("failed to truncate '{}': {}", self.path, err))?;
            file.write_all(contents.as_bytes())
                .map_err(|err| format!("failed to write '{}': {}", self.path, err))?;
            file.sync_all()
                .map_err(|err| format!("failed to flush '{}': {}", self.path, err))?;
            return Ok(());
        }

        fs::write(&self.path, contents)
            .map_err(|err| format!("failed to write '{}': {}", self.path, err))
    }

    fn append_all(&mut self, contents: &str) -> Result<(), String> {
        if let Some(file) = &mut self.file {
            file.write_all(contents.as_bytes())
                .map_err(|err| format!("failed to append to '{}': {}", self.path, err))?;
            return Ok(());
        }

        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)
            .map_err(|err| format!("failed to append to '{}': {}", self.path, err))?;
        file.write_all(contents.as_bytes())
            .map_err(|err| format!("failed to append to '{}': {}", self.path, err))
    }

    fn close(&mut self) {
        self.file = None;
    }
}

fn as_path(value: &Value) -> Result<String, String> {
    match value {
        Value::String(path) => Ok(path.clone()),
        Value::UserObject(ptr) => {
            if ptr.is_null() {
                return Err("file object is null".to_string());
            }
            let handle = unsafe { &*(*ptr as *mut FileHandle) };
            Ok(handle.path.clone())
        }
        _ => Err("expected string path or file object".to_string()),
    }
}

fn as_file_handle(value: &Value) -> Result<*mut FileHandle, String> {
    match value {
        Value::UserObject(ptr) if !ptr.is_null() => Ok(*ptr as *mut FileHandle),
        _ => Err("expected file object".to_string()),
    }
}

pub fn add_library(runtime: &Runtime) -> Result<Library, String> {
    let library = runtime.library("fs")?;

    library.register_function("open file {}", |args: &[Value]| {
        let path = match &args[0] {
            Value::String(path) => path.as_str(),
            _ => return Err("expected string path".to_string()),
        };

        match FileHandle::open(path) {
            Ok(handle) => Ok(Value::UserObject(
                Box::into_raw(Box::new(handle)) as *mut std::ffi::c_void
            )),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("create file {}", |args: &[Value]| {
        let path = match &args[0] {
            Value::String(path) => path.as_str(),
            _ => return Err("expected string path".to_string()),
        };

        match FileHandle::create(path) {
            Ok(handle) => Ok(Value::UserObject(
                Box::into_raw(Box::new(handle)) as *mut std::ffi::c_void
            )),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("delete file {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::remove_file(&path) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("rename file {} to {}", |args: &[Value]| {
        let from = as_path(&args[0])?;
        let to = as_path(&args[1])?;

        match fs::rename(from, to) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("read file {}", |args: &[Value]| {
        match as_file_handle(&args[0]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                match handle.read_all() {
                    Ok(contents) => Ok(Value::String(contents)),
                    Err(_) => Ok(Value::String(String::new())),
                }
            },
            Err(_) => {
                let path = match &args[0] {
                    Value::String(path) => path.as_str(),
                    _ => return Err("expected file object or string path".to_string()),
                };
                match fs::read_to_string(path) {
                    Ok(contents) => Ok(Value::String(contents)),
                    Err(_) => Ok(Value::String(String::new())),
                }
            }
        }
    })?;

    library.register_function("write {} to file {}", |args: &[Value]| {
        let contents = match &args[0] {
            Value::String(contents) => contents.as_str(),
            _ => return Err("expected string contents".to_string()),
        };

        match as_file_handle(&args[1]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                match handle.write_all(contents) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(_) => Ok(Value::Bool(false)),
                }
            },
            Err(_) => {
                let path = match &args[1] {
                    Value::String(path) => path.as_str(),
                    _ => return Err("expected file object or string path".to_string()),
                };
                match fs::write(path, contents) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(_) => Ok(Value::Bool(false)),
                }
            }
        }
    })?;

    library.register_function("append {} to file {}", |args: &[Value]| {
        let contents = match &args[0] {
            Value::String(contents) => contents.as_str(),
            _ => return Err("expected string contents".to_string()),
        };

        match as_file_handle(&args[1]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                match handle.append_all(contents) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(_) => Ok(Value::Bool(false)),
                }
            },
            Err(_) => {
                let path = match &args[1] {
                    Value::String(path) => path.as_str(),
                    _ => return Err("expected file object or string path".to_string()),
                };
                match fs::OpenOptions::new().create(true).append(true).open(path) {
                    Ok(mut file) => match file.write_all(contents.as_bytes()) {
                        Ok(_) => Ok(Value::Bool(true)),
                        Err(_) => Ok(Value::Bool(false)),
                    },
                    Err(_) => Ok(Value::Bool(false)),
                }
            }
        }
    })?;

    library.register_function("close file {}", |args: &[Value]| {
        match as_file_handle(&args[0]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                handle.close();
                let _ = Box::from_raw(handle_ptr);
            },
            Err(_) => return Err("expected file object".to_string()),
        }

        Ok(Value::Bool(true))
    })?;

    library.register_function("file exists {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        Ok(Value::Bool(Path::new(&path).exists()))
    })?;

    library.register_function("path is directory {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        Ok(Value::Bool(Path::new(&path).is_dir()))
    })?;

    library.register_function("create directory {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::create_dir(&path) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("create all directories {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::create_dir_all(&path) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("remove directory {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::remove_dir(&path) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function("remove all directories {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::remove_dir_all(&path) {
            Ok(_) => Ok(Value::Bool(true)),
            Err(_) => Ok(Value::Bool(false)),
        }
    })?;

    library.register_function(
        "read bytes from file {}",
        |args: &[Value]| match as_file_handle(&args[0]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                match fs::read(&handle.path) {
                    Ok(bytes) => Ok(Value::String(String::from_utf8_lossy(&bytes).to_string())),
                    Err(_) => Ok(Value::String(String::new())),
                }
            },
            Err(_) => {
                let path = match &args[0] {
                    Value::String(path) => path.as_str(),
                    _ => return Err("expected file object or string path".to_string()),
                };
                match fs::read(path) {
                    Ok(bytes) => Ok(Value::String(String::from_utf8_lossy(&bytes).to_string())),
                    Err(_) => Ok(Value::String(String::new())),
                }
            }
        },
    )?;

    library.register_function("write bytes {} to file {}", |args: &[Value]| {
        let bytes = match &args[0] {
            Value::String(contents) => contents.as_bytes().to_vec(),
            _ => return Err("expected string contents".to_string()),
        };

        match as_file_handle(&args[1]) {
            Ok(handle_ptr) => unsafe {
                let handle = &mut *(handle_ptr as *mut FileHandle);
                match fs::write(&handle.path, bytes) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(_) => Ok(Value::Bool(false)),
                }
            },
            Err(_) => {
                let path = match &args[1] {
                    Value::String(path) => path.as_str(),
                    _ => return Err("expected file object or string path".to_string()),
                };
                match fs::write(path, bytes) {
                    Ok(_) => Ok(Value::Bool(true)),
                    Err(_) => Ok(Value::Bool(false)),
                }
            }
        }
    })?;

    library.register_function("path metadata {}", |args: &[Value]| {
        let path = match as_path(&args[0]) {
            Ok(path) => path,
            Err(err) => return Err(err),
        };

        match fs::metadata(&path) {
            Ok(metadata) => Ok(Value::String(format!(
                "len={} is_dir={} is_file={}",
                metadata.len(),
                metadata.is_dir(),
                metadata.is_file()
            ))),
            Err(_) => Ok(Value::String(String::new())),
        }
    })?;

    Ok(library)
}

#[cfg(test)]
mod tests {
    use super::add_library;
    use jinx::Runtime;

    #[test]
    fn fs_library_supports_file_objects() {
        let runtime = Runtime::new().unwrap();
        add_library(&runtime).unwrap();

        let temp = std::env::temp_dir().join("jinx_fs_object_test.txt");
        let _ = std::fs::remove_file(&temp);

        let script = runtime
            .execute(format!(
                "import fs\nset f to open file \"{}\"\nwrite \"hello\" to file f\nset content to read file f\nclose file f\n",
                temp.to_string_lossy()
            ))
            .unwrap();

        let mut script = script;
        script.run_to_completion().unwrap();
        assert_eq!(
            script.get_variable("content").unwrap(),
            jinx::Value::String("hello".to_string())
        );

        std::fs::remove_file(temp).ok();
    }
}
