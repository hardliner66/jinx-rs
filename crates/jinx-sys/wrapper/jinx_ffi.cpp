#include "jinx_ffi.h"

#include <cstdlib>
#include <cstring>
#include <memory>
#include <string>
#include <vector>

#include "Jinx.h"

struct JinxRuntime
{
    std::shared_ptr<Jinx::IRuntime> runtime;
};

struct JinxLibrary
{
    Jinx::LibraryPtr library;
};

struct JinxScript
{
    std::shared_ptr<Jinx::IScript> script;
};

struct JinxBuffer
{
    Jinx::BufferPtr buffer;
};

struct JinxCoroutine
{
    Jinx::CoroutinePtr coroutine;
};

struct JinxUserObjectHolder : public Jinx::IUserObject
{
    void *ptr = nullptr;
};

static Jinx::BufferPtr compile_with_imports(
    Jinx::IRuntime *runtime,
    const char *script_text,
    const Jinx::String &script_name,
    const std::vector<Jinx::String> &imported_libraries)
{
    const auto count = imported_libraries.size();
    switch (count)
    {
    case 0:
        return runtime->Compile(script_text, script_name, {});
    case 1:
        return runtime->Compile(script_text, script_name, {imported_libraries[0]});
    case 2:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1]});
    case 3:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2]});
    case 4:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3]});
    case 5:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4]});
    case 6:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5]});
    case 7:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5], imported_libraries[6]});
    case 8:
        return runtime->Compile(script_text, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5], imported_libraries[6], imported_libraries[7]});
    default:
        return runtime->Compile(script_text, script_name, {});
    }
}

static Jinx::ScriptPtr execute_with_imports(
    Jinx::IRuntime *runtime,
    const char *script_text,
    const Jinx::String &script_name,
    const std::vector<Jinx::String> &imported_libraries)
{
    const auto count = imported_libraries.size();
    switch (count)
    {
    case 0:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {});
    case 1:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0]});
    case 2:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1]});
    case 3:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2]});
    case 4:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3]});
    case 5:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4]});
    case 6:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5]});
    case 7:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5], imported_libraries[6]});
    case 8:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {imported_libraries[0], imported_libraries[1], imported_libraries[2], imported_libraries[3], imported_libraries[4], imported_libraries[5], imported_libraries[6], imported_libraries[7]});
    default:
        return runtime->ExecuteScript(script_text, nullptr, script_name, {});
    }
}

static JinxValue to_ffi_value(const Jinx::Variant &value)
{
    JinxValue out{};
    out.kind = JINX_VALUE_NULL;
    out.value.number = 0.0;

    if (value.IsNull())
    {
        return out;
    }

    if (value.IsBoolean())
    {
        out.kind = JINX_VALUE_BOOLEAN;
        out.value.boolean = value.GetBoolean();
        return out;
    }

    if (value.IsInteger())
    {
        out.kind = JINX_VALUE_INTEGER;
        out.value.integer = value.GetInteger();
        return out;
    }

    if (value.IsNumber())
    {
        out.kind = JINX_VALUE_NUMBER;
        out.value.number = value.GetNumber();
        return out;
    }

    if (value.IsString())
    {
        auto text = value.GetString();
        const char *ptr = text.c_str();
        const size_t len = std::strlen(ptr);
        char *copy = static_cast<char *>(std::malloc(len + 1));
        if (copy == nullptr)
        {
            return out;
        }
        std::memcpy(copy, ptr, len + 1);
        out.kind = JINX_VALUE_STRING;
        out.value.string = copy;
        return out;
    }

    if (value.IsFunction())
    {
        out.kind = JINX_VALUE_FUNCTION;
        out.value.integer = static_cast<long long>(value.GetFunction());
        return out;
    }

    if (value.IsCoroutine())
    {
        out.kind = JINX_VALUE_COROUTINE;
        out.value.ptr = nullptr;
        return out;
    }

    if (value.IsUserObject())
    {
        const auto user_object = value.GetUserObject();
        const auto holder = std::dynamic_pointer_cast<JinxUserObjectHolder>(user_object);
        out.kind = JINX_VALUE_USER_OBJECT;
        out.value.ptr = holder ? holder->ptr : nullptr;
        return out;
    }

    if (value.IsCollection())
    {
        out.kind = JINX_VALUE_COLLECTION;
        out.value.ptr = nullptr;
        return out;
    }

    if (value.IsCollectionItr())
    {
        out.kind = JINX_VALUE_COLLECTION_ITERATOR;
        out.value.ptr = nullptr;
        return out;
    }

    if (value.IsBuffer())
    {
        out.kind = JINX_VALUE_BUFFER;
        out.value.ptr = nullptr;
        return out;
    }

    if (value.IsGuid())
    {
        out.kind = JINX_VALUE_GUID;
        const auto guid = value.GetGuid();
        std::memset(out.value.guid, 0, sizeof(out.value.guid));
        std::memcpy(out.value.guid, &guid, sizeof(guid));
        return out;
    }

    if (value.IsValType())
    {
        out.kind = JINX_VALUE_VAL_TYPE;
        out.value.value_type = static_cast<uint32_t>(value.GetValType());
        return out;
    }

    return out;
}

static Jinx::Variant from_ffi_value(const JinxValue &value)
{
    switch (value.kind)
    {
    case JINX_VALUE_NULL:
        return Jinx::Variant();
    case JINX_VALUE_NUMBER:
        return Jinx::Variant(value.value.number);
    case JINX_VALUE_INTEGER:
        return Jinx::Variant(static_cast<int64_t>(value.value.integer));
    case JINX_VALUE_BOOLEAN:
        return Jinx::Variant(value.value.boolean);
    case JINX_VALUE_STRING:
        if (value.value.string == nullptr)
        {
            return Jinx::Variant();
        }
        return Jinx::Variant(Jinx::String(value.value.string));
    case JINX_VALUE_FUNCTION:
        return Jinx::Variant(static_cast<Jinx::RuntimeID>(value.value.integer));
    case JINX_VALUE_COLLECTION:
    case JINX_VALUE_COLLECTION_ITERATOR:
    case JINX_VALUE_COROUTINE:
    case JINX_VALUE_BUFFER:
        return Jinx::Variant();
    case JINX_VALUE_USER_OBJECT:
    {
        auto holder = std::make_shared<JinxUserObjectHolder>();
        holder->ptr = value.value.ptr;
        return Jinx::Variant(holder);
    }
    case JINX_VALUE_GUID:
    {
        Jinx::Guid guid{};
        std::memcpy(&guid, value.value.guid, sizeof(guid));
        return Jinx::Variant(guid);
    }
    case JINX_VALUE_VAL_TYPE:
        return Jinx::Variant(static_cast<Jinx::ValueType>(value.value.value_type));
    default:
        return Jinx::Variant();
    }
}

extern "C"
{
    static Jinx::GlobalParams make_default_params()
    {
        Jinx::GlobalParams params;
        params.enableLogging = false;
        params.logSymbols = false;
        params.logBytecode = false;
        params.enableDebugInfo = true;
        params.maxInstructions = 2000;
        params.errorOnMaxInstrunctions = true;
        return params;
    }

    static Jinx::GlobalParams make_params_from_config(const JinxGlobalParams *config)
    {
        Jinx::GlobalParams params = make_default_params();
        if (config == nullptr)
        {
            return params;
        }

        params.enableLogging = config->enable_logging;
        params.logSymbols = config->log_symbols;
        params.logBytecode = config->log_bytecode;
        params.enableDebugInfo = config->enable_debug_info;
        params.maxInstructions = config->max_instructions;
        params.errorOnMaxInstrunctions = config->error_on_max_instructions;
        return params;
    }

    void jinx_value_free(JinxValue value)
    {
        if (value.kind == JINX_VALUE_STRING && value.value.string != nullptr)
        {
            std::free(value.value.string);
            value.value.string = nullptr;
        }
    }

    void jinx_string_free(char *text)
    {
        std::free(text);
    }

    JinxRuntime *jinx_runtime_create(void)
    {
        return jinx_runtime_create_with_config(nullptr);
    }

    JinxRuntime *jinx_runtime_create_with_config(const JinxGlobalParams *config)
    {
        static bool initialized = false;
        if (!initialized)
        {
            Jinx::Initialize(make_params_from_config(config));
            initialized = true;
        }

        auto *runtime = new JinxRuntime();
        runtime->runtime = Jinx::CreateRuntime();
        return runtime;
    }

    void jinx_runtime_destroy(JinxRuntime *runtime)
    {
        delete runtime;
    }

    JinxBuffer *jinx_runtime_compile(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count)
    {
        return jinx_runtime_compile_with_libraries(runtime, script_text, name, libraries, library_count);
    }

    JinxBuffer *jinx_runtime_compile_with_libraries(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count)
    {
        if (runtime == nullptr || script_text == nullptr)
        {
            return nullptr;
        }

        std::vector<Jinx::String> imported_libraries;
        imported_libraries.reserve(library_count);
        for (size_t i = 0; i < library_count; ++i)
        {
            if (libraries == nullptr || libraries[i] == nullptr)
            {
                continue;
            }
            imported_libraries.emplace_back(libraries[i]);
        }

        Jinx::String script_name = (name != nullptr) ? Jinx::String(name) : Jinx::String();
        const auto bytecode = compile_with_imports(runtime->runtime.get(), script_text, script_name, imported_libraries);
        if (!bytecode)
        {
            return nullptr;
        }

        auto *buffer = new JinxBuffer();
        buffer->buffer = bytecode;
        return buffer;
    }

    JinxScript *jinx_runtime_create_script(JinxRuntime *runtime, JinxBuffer *bytecode, void *user_context)
    {
        if (runtime == nullptr || bytecode == nullptr || bytecode->buffer == nullptr)
        {
            return nullptr;
        }

        auto *script_handle = new JinxScript();
        script_handle->script = runtime->runtime->CreateScript(bytecode->buffer, user_context);
        if (script_handle->script == nullptr)
        {
            delete script_handle;
            return nullptr;
        }

        return script_handle;
    }

    JinxScript *jinx_runtime_execute(JinxRuntime *runtime, const char *script_text, const char *name)
    {
        return jinx_runtime_execute_with_libraries(runtime, script_text, name, nullptr, 0);
    }

    JinxScript *jinx_runtime_execute_with_libraries(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count)
    {
        if (runtime == nullptr || script_text == nullptr)
        {
            return nullptr;
        }

        std::vector<Jinx::String> imported_libraries;
        imported_libraries.reserve(library_count);
        for (size_t i = 0; i < library_count; ++i)
        {
            if (libraries == nullptr || libraries[i] == nullptr)
            {
                continue;
            }
            imported_libraries.emplace_back(libraries[i]);
        }

        auto *script_handle = new JinxScript();
        Jinx::String script_name = (name != nullptr) ? Jinx::String(name) : Jinx::String();
        script_handle->script = execute_with_imports(runtime->runtime.get(), script_text, script_name, imported_libraries);
        if (script_handle->script == nullptr)
        {
            delete script_handle;
            return nullptr;
        }

        return script_handle;
    }

    JinxLibrary *jinx_runtime_get_library(JinxRuntime *runtime, const char *name)
    {
        if (runtime == nullptr || name == nullptr)
        {
            return nullptr;
        }

        auto *library = new JinxLibrary();
        library->library = runtime->runtime->GetLibrary(Jinx::String(name));
        if (!library->library)
        {
            delete library;
            return nullptr;
        }

        return library;
    }

    const void *jinx_buffer_get_data(const JinxBuffer *buffer)
    {
        if (buffer == nullptr || buffer->buffer == nullptr)
        {
            return nullptr;
        }

        return buffer->buffer->Ptr();
    }

    size_t jinx_buffer_get_size(const JinxBuffer *buffer)
    {
        if (buffer == nullptr || buffer->buffer == nullptr)
        {
            return 0;
        }

        return buffer->buffer->Size();
    }

    JinxBuffer *jinx_buffer_from_bytes(const void *data, size_t length)
    {
        auto *buffer = new JinxBuffer();
        buffer->buffer = Jinx::CreateBuffer();
        if (data != nullptr && length > 0)
        {
            buffer->buffer->Write(data, length);
        }
        return buffer;
    }

    void jinx_buffer_destroy(JinxBuffer *buffer)
    {
        delete buffer;
    }

    void jinx_runtime_get_script_performance_stats(JinxRuntime *runtime, bool reset_stats, JinxPerformanceStats *stats)
    {
        if (runtime == nullptr || stats == nullptr)
        {
            return;
        }

        const auto perf = runtime->runtime->GetScriptPerformanceStats(reset_stats);
        stats->compilation_time_ns = perf.compilationTimeNs;
        stats->execution_time_ns = perf.executionTimeNs;
        stats->perf_time_ns = perf.perfTimeNs;
        stats->script_compilation_count = perf.scriptCompilationCount;
        stats->script_execution_count = perf.scriptExecutionCount;
        stats->script_completion_count = perf.scriptCompletionCount;
        stats->instruction_count = perf.instructionCount;
    }

    JinxBuffer *jinx_runtime_strip_debug_info(const JinxRuntime *runtime, const JinxBuffer *bytecode)
    {
        if (runtime == nullptr || bytecode == nullptr || bytecode->buffer == nullptr)
        {
            return nullptr;
        }

        const auto stripped = runtime->runtime->StripDebugInfo(bytecode->buffer);
        if (!stripped)
        {
            return nullptr;
        }

        auto *buffer = new JinxBuffer();
        buffer->buffer = stripped;
        return buffer;
    }

    void jinx_library_destroy(JinxLibrary *library)
    {
        delete library;
    }

    bool jinx_library_register_function(JinxLibrary *library, const char *name, JinxRustCallback callback, void *user_data)
    {
        if (library == nullptr || name == nullptr || callback == nullptr)
        {
            return false;
        }

        return library->library->RegisterFunction(
            Jinx::Visibility::Public,
            Jinx::String(name),
            [callback, user_data](Jinx::ScriptPtr script, const Jinx::Parameters &params) -> Jinx::Variant
            {
                std::vector<JinxValue> values;
                values.reserve(params.size());
                for (const auto &param : params)
                {
                    values.push_back(to_ffi_value(param));
                }

                const JinxValue *arguments = values.empty() ? nullptr : values.data();
                JinxValue result = callback(arguments, values.size(), user_data);
                Jinx::Variant converted = from_ffi_value(result);
                jinx_value_free(result);
                return converted;
            });
    }

    bool jinx_library_register_property(JinxLibrary *library, const char *name, JinxValue value, bool read_only)
    {
        if (library == nullptr || name == nullptr)
        {
            return false;
        }

        return library->library->RegisterProperty(
            Jinx::Visibility::Public,
            read_only ? Jinx::Access::ReadOnly : Jinx::Access::ReadWrite,
            Jinx::String(name),
            from_ffi_value(value));
    }

    JinxValue jinx_library_get_property(const JinxLibrary *library, const char *name)
    {
        JinxValue out{};
        if (library == nullptr || name == nullptr)
        {
            return out;
        }

        return to_ffi_value(library->library->GetProperty(Jinx::String(name)));
    }

    void jinx_library_set_property(JinxLibrary *library, const char *name, JinxValue value)
    {
        if (library == nullptr || name == nullptr)
        {
            return;
        }

        library->library->SetProperty(Jinx::String(name), from_ffi_value(value));
    }

    bool jinx_script_execute(JinxScript *script)
    {
        if (script == nullptr || script->script == nullptr)
        {
            return false;
        }

        return script->script->Execute();
    }

    bool jinx_script_is_finished(const JinxScript *script)
    {
        if (script == nullptr || script->script == nullptr)
        {
            return true;
        }

        return script->script->IsFinished();
    }

    char *jinx_script_get_name(const JinxScript *script)
    {
        if (script == nullptr || script->script == nullptr)
        {
            return nullptr;
        }

        const auto &name = script->script->GetName();
        const auto length = name.size();
        char *copy = static_cast<char *>(std::malloc(length + 1));
        if (copy == nullptr)
        {
            return nullptr;
        }
        std::memcpy(copy, name.c_str(), length + 1);
        return copy;
    }

    void *jinx_script_get_user_context(const JinxScript *script)
    {
        if (script == nullptr || script->script == nullptr)
        {
            return nullptr;
        }

        return std::any_cast<void *>(script->script->GetUserContext());
    }

    JinxLibrary *jinx_script_get_library(const JinxScript *script)
    {
        if (script == nullptr || script->script == nullptr)
        {
            return nullptr;
        }

        auto *library = new JinxLibrary();
        library->library = script->script->GetLibrary();
        if (!library->library)
        {
            delete library;
            return nullptr;
        }

        return library;
    }

    JinxValue jinx_script_get_variable(const JinxScript *script, const char *name)
    {
        JinxValue out{};
        if (script == nullptr || name == nullptr || script->script == nullptr)
        {
            return out;
        }

        return to_ffi_value(script->script->GetVariable(Jinx::String(name)));
    }

    void jinx_script_set_variable(JinxScript *script, const char *name, JinxValue value)
    {
        if (script == nullptr || name == nullptr || script->script == nullptr)
        {
            return;
        }

        script->script->SetVariable(Jinx::String(name), from_ffi_value(value));
    }

    JinxValue jinx_script_call_function(JinxScript *script, const char *name, const JinxValue *args, size_t count)
    {
        JinxValue out{};
        if (script == nullptr || name == nullptr || script->script == nullptr)
        {
            return out;
        }

        Jinx::Parameters params;
        params.reserve(count);
        for (size_t i = 0; i < count; ++i)
        {
            params.push_back(from_ffi_value(args[i]));
        }

        const auto library = script->script->GetLibrary();
        const auto id = script->script->FindFunction(library, Jinx::String(name));
        if (id == Jinx::InvalidID)
        {
            return out;
        }

        return to_ffi_value(script->script->CallFunction(id, params));
    }

    JinxCoroutine *jinx_script_call_async_function(JinxScript *script, const char *name, const JinxValue *args, size_t count)
    {
        if (script == nullptr || name == nullptr || script->script == nullptr)
        {
            return nullptr;
        }

        Jinx::Parameters params;
        params.reserve(count);
        for (size_t i = 0; i < count; ++i)
        {
            params.push_back(from_ffi_value(args[i]));
        }

        const auto library = script->script->GetLibrary();
        const auto id = script->script->FindFunction(library, Jinx::String(name));
        if (id == Jinx::InvalidID)
        {
            return nullptr;
        }

        auto *coroutine = new JinxCoroutine();
        coroutine->coroutine = script->script->CallAsyncFunction(id, params);
        if (!coroutine->coroutine)
        {
            delete coroutine;
            return nullptr;
        }

        return coroutine;
    }

    bool jinx_coroutine_is_finished(const JinxCoroutine *coroutine)
    {
        if (coroutine == nullptr || coroutine->coroutine == nullptr)
        {
            return true;
        }
        return coroutine->coroutine->IsFinished();
    }

    JinxValue jinx_coroutine_get_return_value(const JinxCoroutine *coroutine)
    {
        JinxValue out{};
        if (coroutine == nullptr || coroutine->coroutine == nullptr)
        {
            return out;
        }
        return to_ffi_value(coroutine->coroutine->GetReturnValue());
    }

    void jinx_coroutine_destroy(JinxCoroutine *coroutine)
    {
        delete coroutine;
    }

    void jinx_script_destroy(JinxScript *script)
    {
        delete script;
    }
}
