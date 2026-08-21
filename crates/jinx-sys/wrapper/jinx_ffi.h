#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C"
{
#endif

    typedef enum JinxValueType
    {
        JINX_VALUE_NULL = 0,
        JINX_VALUE_NUMBER = 1,
        JINX_VALUE_INTEGER = 2,
        JINX_VALUE_BOOLEAN = 3,
        JINX_VALUE_STRING = 4,
        JINX_VALUE_COLLECTION = 5,
        JINX_VALUE_COLLECTION_ITERATOR = 6,
        JINX_VALUE_FUNCTION = 7,
        JINX_VALUE_COROUTINE = 8,
        JINX_VALUE_USER_OBJECT = 9,
        JINX_VALUE_BUFFER = 10,
        JINX_VALUE_GUID = 11,
        JINX_VALUE_VAL_TYPE = 12
    } JinxValueType;

    typedef union JinxValueUnion
    {
        double number;
        long long integer;
        bool boolean;
        char *string;
        void *ptr;
        unsigned char guid[16];
        uint32_t value_type;
    } JinxValueUnion;

    typedef struct JinxValue
    {
        JinxValueType kind;
        JinxValueUnion value;
    } JinxValue;

    typedef JinxValue (*JinxRustCallback)(const JinxValue *args, size_t count, void *user_data);

    typedef struct JinxRuntime JinxRuntime;
    typedef struct JinxLibrary JinxLibrary;
    typedef struct JinxScript JinxScript;
    typedef struct JinxCoroutine JinxCoroutine;
    typedef struct JinxBuffer JinxBuffer;

    typedef struct JinxGlobalParams
    {
        bool enable_logging;
        bool log_symbols;
        bool log_bytecode;
        bool enable_debug_info;
        uint32_t max_instructions;
        bool error_on_max_instructions;
    } JinxGlobalParams;

    typedef struct JinxPerformanceStats
    {
        uint64_t compilation_time_ns;
        uint64_t execution_time_ns;
        uint64_t perf_time_ns;
        uint64_t script_compilation_count;
        uint64_t script_execution_count;
        uint64_t script_completion_count;
        uint64_t instruction_count;
    } JinxPerformanceStats;

    void jinx_value_free(JinxValue value);
    void jinx_string_free(char *text);
    void jinx_buffer_destroy(JinxBuffer *buffer);
    const void *jinx_buffer_get_data(const JinxBuffer *buffer);
    size_t jinx_buffer_get_size(const JinxBuffer *buffer);
    JinxBuffer *jinx_buffer_from_bytes(const void *data, size_t length);

    JinxRuntime *jinx_runtime_create(void);
    JinxRuntime *jinx_runtime_create_with_config(const JinxGlobalParams *config);
    void jinx_runtime_destroy(JinxRuntime *runtime);
    JinxBuffer *jinx_runtime_compile(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count);
    JinxBuffer *jinx_runtime_compile_with_libraries(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count);
    JinxScript *jinx_runtime_create_script(JinxRuntime *runtime, JinxBuffer *bytecode, void *user_context);
    JinxScript *jinx_runtime_execute(JinxRuntime *runtime, const char *script_text, const char *name);
    JinxScript *jinx_runtime_execute_with_libraries(JinxRuntime *runtime, const char *script_text, const char *name, const char *const *libraries, size_t library_count);
    JinxLibrary *jinx_runtime_get_library(JinxRuntime *runtime, const char *name);
    void jinx_runtime_get_script_performance_stats(JinxRuntime *runtime, bool reset_stats, JinxPerformanceStats *stats);
    JinxBuffer *jinx_runtime_strip_debug_info(const JinxRuntime *runtime, const JinxBuffer *bytecode);

    void jinx_library_destroy(JinxLibrary *library);
    bool jinx_library_register_function(JinxLibrary *library, const char *name, JinxRustCallback callback, void *user_data);
    bool jinx_library_register_property(JinxLibrary *library, const char *name, JinxValue value, bool read_only);
    JinxValue jinx_library_get_property(const JinxLibrary *library, const char *name);
    void jinx_library_set_property(JinxLibrary *library, const char *name, JinxValue value);

    bool jinx_script_execute(JinxScript *script);
    bool jinx_script_is_finished(const JinxScript *script);
    void jinx_script_destroy(JinxScript *script);
    char *jinx_script_get_name(const JinxScript *script);
    void *jinx_script_get_user_context(const JinxScript *script);
    JinxLibrary *jinx_script_get_library(const JinxScript *script);
    JinxValue jinx_script_get_variable(const JinxScript *script, const char *name);
    void jinx_script_set_variable(JinxScript *script, const char *name, JinxValue value);
    JinxValue jinx_script_call_function(JinxScript *script, const char *name, const JinxValue *args, size_t count);
    JinxCoroutine *jinx_script_call_async_function(JinxScript *script, const char *name, const JinxValue *args, size_t count);
    bool jinx_coroutine_is_finished(const JinxCoroutine *coroutine);
    JinxValue jinx_coroutine_get_return_value(const JinxCoroutine *coroutine);
    void jinx_coroutine_destroy(JinxCoroutine *coroutine);

#ifdef __cplusplus
}
#endif
