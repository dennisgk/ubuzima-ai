// ABI declarations pinned to llama-cpp-sys-2 0.1.161 / mtmd-helper.h.
// C++ exceptions must be caught before returning through Rust's C ABI.
#include <cstdint>
#include <cstdio>
#include <exception>
#include <stdexcept>
struct mtmd_context;
struct llama_context;
struct mtmd_input_chunks;
extern "C" int32_t mtmd_helper_eval_chunks(mtmd_context *, llama_context *, const mtmd_input_chunks *, int32_t, int32_t, int32_t, bool, int32_t *);
static thread_local char last_error[512] = {};
template<typename F> static int32_t guarded(F fn) noexcept {
    last_error[0] = 0;
    try { return fn(); }
    catch (const std::exception &e) { std::snprintf(last_error, sizeof(last_error), "%s", e.what()); }
    catch (...) { std::snprintf(last_error, sizeof(last_error), "Unknown native vision exception"); }
    return -1001;
}
extern "C" const char * ubuzima_mtmd_last_exception() noexcept { return last_error; }
extern "C" int32_t ubuzima_mtmd_eval_chunks(mtmd_context *m, llama_context *l, const mtmd_input_chunks *c, int32_t p, int32_t s, int32_t b, bool logits, int32_t *out) noexcept {
    return guarded([&] { return mtmd_helper_eval_chunks(m,l,c,p,s,b,logits,out); });
}
extern "C" int32_t ubuzima_mtmd_test_exception() noexcept {
    return guarded([]() -> int32_t { throw std::runtime_error("synthetic vision exception"); });
}
