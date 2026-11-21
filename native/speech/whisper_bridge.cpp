#include "whisper.h"
#include <algorithm>
#include <cstring>
#include <cstdlib>
#include <exception>
#include <string>

using Cancel = bool (*)(void *);
struct Cancellation { Cancel callback; void *data; };
static bool cancelled(void *data) {
    auto *state = static_cast<Cancellation *>(data);
    return state->callback && state->callback(state->data);
}
static void quiet(enum ggml_log_level, const char *, void *) {}
static int error(const std::string &message, char *out, size_t size) {
    if (size) { size_t n = std::min(message.size(),size-1); std::memcpy(out,message.data(),n); out[n]=0; }
    return -1;
}
extern "C" __declspec(dllexport) int ubuzima_transcribe(
    const char *model, const float *samples, int count, const char *language,
    Cancel callback, void *data, char *out, size_t capacity, char *err, size_t err_capacity) {
    whisper_context *context = nullptr;
    try {
        if (!std::getenv("UBUZIMA_NATIVE_LOG")) whisper_log_set(quiet,nullptr);
        auto settings = whisper_context_default_params();
        settings.use_gpu = true;
        settings.flash_attn = true;
        context = whisper_init_from_file_with_params(model,settings);
        if (!context) return error("Could not load the installed Whisper checkpoint",err,err_capacity);
        auto params = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
        params.n_threads = 4;
        params.language = language;
        params.translate = false;
        params.no_context = true;
        params.no_timestamps = true;
        params.print_special = false;
        params.print_progress = false;
        params.print_realtime = false;
        params.print_timestamps = false;
        params.temperature = 0;
        params.temperature_inc = 0;
        params.max_tokens = 256;
        Cancellation cancellation{callback,data};
        params.abort_callback = cancelled;
        params.abort_callback_user_data = &cancellation;
        int code = whisper_full(context,params,samples,count);
        if (cancelled(&cancellation)) { whisper_free(context); return error("Cancelled",err,err_capacity); }
        if (code != 0) { whisper_free(context); return error("Whisper transcription failed: "+std::to_string(code),err,err_capacity); }
        std::string result;
        for (int i=0;i<whisper_full_n_segments(context);++i) result += whisper_full_get_segment_text(context,i);
        whisper_free(context); context=nullptr;
        if (result.size() >= capacity) return error("Transcription exceeds the output limit",err,err_capacity);
        std::memcpy(out,result.data(),result.size()); out[result.size()]=0;
        return static_cast<int>(result.size());
    } catch (const std::exception &e) {
        if (context) whisper_free(context);
        return error(e.what(),err,err_capacity);
    }
}
