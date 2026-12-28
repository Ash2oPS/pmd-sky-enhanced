// Standalone silent lab. No input, audio focus request or volume operation.
// The same callback body runs on the PC with synthetic output buffers.
#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <thread>
#include <type_traits>

#ifdef __ANDROID__
#include <aaudio/AAudio.h>
#endif

namespace {
using Counter = std::atomic<uint32_t>;
static_assert(Counter::is_always_lock_free);
constexpr uint32_t Rate = 48000, Capacity = 960, Closed = UINT32_MAX;
constexpr uint32_t Transitions = 20;

uint64_t now() noexcept {
    using namespace std::chrono;
    return static_cast<uint64_t>(duration_cast<nanoseconds>(steady_clock::now().time_since_epoch()).count());
}

uint32_t elapsed(uint64_t start) noexcept {
    return static_cast<uint32_t>(std::min<uint64_t>(now() - start, UINT32_MAX));
}

enum class Reason : uint32_t { None, Focus, Disconnect, Restart, End, DriverError };

// Each generation owns its own non-reusable queue. Markers are indistinguishable
// prepared frames of silence, represented by a count rather than sample data.
// One control producer, one serialized consumer. A terminal exchange cannot
// be undone by an in-flight producer or consumer compare/exchange.
struct Epoch {
    Counter depth{0}, reason{0}, discarded{0}, collisions{0}, high{0};
    Counter calls{0}, frames{0}, shortfall{0}, late{0}, overBudget{0};
    Counter firstNs{Closed}, maxNs{0}, minFrames{Closed}, maxFrames{0};
    Counter driverError{0}, invalid{0};
    std::array<Counter, 16> bins{};
    uint64_t started = 0;

    void start(uint32_t target) noexcept {
        started = now();
        topUp(target);
    }

    void topUp(uint32_t target) noexcept {
        target = std::min(target, Capacity);
        auto old = depth.load();
        if (old < target && depth.compare_exchange_strong(old, target)) {
            high.store(std::max(high.load(), target));
        }
    }

    void retire(Reason why) noexcept {
        const auto pending = depth.exchange(Closed);
        if (pending != Closed) {
            discarded.store(pending);
            reason.store(static_cast<uint32_t>(why));
        }
    }

    void fail(int32_t code) noexcept {
        driverError.store(static_cast<uint32_t>(code));
        retire(Reason::DriverError);
    }

    // Called only for a negotiated pair of interleaved floats. The driver
    // lends exactly n frames of writable storage until this function returns.
    bool render(void* output, int32_t n) noexcept {
        const auto begin = now();
        if (!output || n <= 0 || static_cast<uint32_t>(n) > UINT32_MAX / (2 * sizeof(float))) {
            ++invalid;
            return false;
        }
        const uint32_t count = static_cast<uint32_t>(n);
        std::memset(output, 0, static_cast<size_t>(count) * 2 * sizeof(float));
        auto old = depth.load();
        uint32_t used = 0;
        if (old != Closed) {
            const auto take = std::min(old, count);
            if (depth.compare_exchange_strong(old, old - take)) {
                used = take;
            } else if (old != Closed) {
                ++collisions; // Never spin on a refill.
            }
        }
        if (old == Closed) {
            ++late;
            return false;
        }
        ++calls;
        frames += count;
        shortfall += count - used;
        if (used && firstNs.load() == Closed) firstNs.store(elapsed(started));
        minFrames.store(std::min(minFrames.load(), count));
        maxFrames.store(std::max(maxFrames.load(), count));
        const auto ns = elapsed(begin);
        maxNs.store(std::max(maxNs.load(), ns));
        if (uint64_t(ns) * Rate > uint64_t(count) * 1000000000) ++overBudget;
        size_t bin = 0;
        while (bin + 1 < bins.size() && ns > (1000u << bin)) ++bin;
        ++bins[bin];
        return true;
    }

    // Upper bounds in microseconds. The final bucket is open-ended.
    uint32_t percentile(uint32_t p) const noexcept {
        uint64_t sum = 0;
        for (size_t i = 0; i + 1 < bins.size(); ++i) {
            sum += bins[i].load();
            if (sum * 100 >= uint64_t(calls.load()) * p) return 1u << i;
        }
        return Closed;
    }
};

#ifdef __ANDROID__
// Process-lifetime storage with no exit destructors or released allocations.
// Never recycle the context even after close: a delayed error on generation N
// must not dereference a stack frame or retire the queue for generation N+1.
// The control thread alone owns builders and stream handles. Neither callback
// retains the borrowed buffer, handles the stream, allocates, waits or logs.
static_assert(std::is_trivially_destructible_v<Epoch>);
Epoch epochs[Transitions + 1]{};

aaudio_data_callback_result_t data(AAudioStream*, void* context, void* output, int32_t n) noexcept {
    return static_cast<Epoch*>(context)->render(output, n)
        ? AAUDIO_CALLBACK_RESULT_CONTINUE : AAUDIO_CALLBACK_RESULT_STOP;
}

void error(AAudioStream*, void* context, aaudio_result_t code) noexcept {
    static_cast<Epoch*>(context)->fail(code);
}

bool session(uint32_t index, uint64_t transitionStart) {
    Epoch& epoch = epochs[index];
    AAudioStreamBuilder* builder = nullptr;
    const auto created = AAudio_createStreamBuilder(&builder);
    if (created != AAUDIO_OK) {
        std::printf("builder_error=%d\n", created);
        return false;
    }
    AAudioStreamBuilder_setDirection(builder, AAUDIO_DIRECTION_OUTPUT);
    AAudioStreamBuilder_setFormat(builder, AAUDIO_FORMAT_PCM_FLOAT);
    AAudioStreamBuilder_setChannelCount(builder, 2);
    AAudioStreamBuilder_setSampleRate(builder, Rate);
    AAudioStreamBuilder_setSharingMode(builder, AAUDIO_SHARING_MODE_SHARED);
    AAudioStreamBuilder_setUsage(builder, AAUDIO_USAGE_GAME);
    AAudioStreamBuilder_setPerformanceMode(builder, AAUDIO_PERFORMANCE_MODE_LOW_LATENCY);
    AAudioStreamBuilder_setDataCallback(builder, data, &epoch);
    AAudioStreamBuilder_setErrorCallback(builder, error, &epoch);
    AAudioStream* stream = nullptr;
    const auto opened = AAudioStreamBuilder_openStream(builder, &stream);
    const auto deleted = AAudioStreamBuilder_delete(builder);
    if (opened != AAUDIO_OK) {
        std::printf("open_error=%d builder_delete=%d\n", opened, deleted);
        return false;
    }
    const auto rate = AAudioStream_getSampleRate(stream);
    const auto channels = AAudioStream_getChannelCount(stream);
    const auto format = AAudioStream_getFormat(stream);
    const auto sharing = AAudioStream_getSharingMode(stream);
    const auto mode = AAudioStream_getPerformanceMode(stream);
    const auto usage = AAudioStream_getUsage(stream);
    const auto burst = AAudioStream_getFramesPerBurst(stream);
    const auto capacity = AAudioStream_getBufferCapacityInFrames(stream);
    std::printf("epoch=%u rate=%d channels=%d format=%d burst=%d capacity=%d "
                "low_latency=%d shared=%d game=%d builder_delete=%d\n",
                index, rate, channels, format, burst, capacity,
                mode == AAUDIO_PERFORMANCE_MODE_LOW_LATENCY, sharing == AAUDIO_SHARING_MODE_SHARED,
                usage == AAUDIO_USAGE_GAME, deleted);
    if (rate != int32_t(Rate) || channels != 2 || format != AAUDIO_FORMAT_PCM_FLOAT
            || burst < 1 || burst > INT32_MAX / 2 || capacity < 1 || deleted != AAUDIO_OK) {
        std::printf("unsupported=1 close=%d\n", AAudioStream_close(stream));
        return false;
    }
    const auto requested = burst * 2;
    const auto result = AAudioStream_setBufferSizeInFrames(stream, requested);
    const auto initial = AAudioStream_getBufferSizeInFrames(stream);
    const auto prior = AAudioStream_getXRunCount(stream);
    std::printf("buffer_requested=%d buffer_result=%d initial=%d refused=%d\n",
                requested, result, initial, result != requested || initial != requested);
    const uint64_t duration = index == 0 ? 60000000000ULL : 250000000ULL;
    epoch.start(static_cast<uint32_t>(requested));
    const auto start = AAudioStream_requestStart(stream);
    uint64_t lastProgress = epoch.started;
    uint32_t callbacks = 0;
    bool complete = false;
    if (start == AAUDIO_OK) {
        while (epoch.driverError.load() == 0 && epoch.invalid.load() == 0) {
            const auto time = now();
            const auto calls = epoch.calls.load();
            if (calls != callbacks) {
                lastProgress = time;
                callbacks = calls;
            }
            if (time - lastProgress > 2000000000ULL) break;
            const auto first = epoch.firstNs.load();
            // Count the requested interval from fresh data, not from opening.
            if (first != Closed && time - epoch.started >= duration + first) {
                complete = callbacks > 1 && time - lastProgress < 100000000ULL;
                break;
            }
            if (time - epoch.started > duration + 3000000000ULL) break;
            epoch.topUp(static_cast<uint32_t>(requested));
            std::this_thread::sleep_for(std::chrono::milliseconds(1));
        }
    }
    const auto ran = now() - epoch.started;
    // Synthetic loss notifications use the same terminal operation as a
    // real driver error. No Java focus service or physical unplug is implied.
    const auto why = index == Transitions ? Reason::End :
        (index % 3 == 0 ? Reason::Focus : index % 3 == 1 ? Reason::Disconnect : Reason::Restart);
    epoch.retire(why);
    const auto finalSize = AAudioStream_getBufferSizeInFrames(stream);
    const auto after = AAudioStream_getXRunCount(stream);
    const auto stop = AAudioStream_requestStop(stream);
    const auto close = AAudioStream_close(stream);
    const auto first = epoch.firstNs.load();
    const auto resume = first == Closed ? -1LL :
        static_cast<long long>((epoch.started - transitionStart + first) / 1000);
    std::printf("epoch=%u wall_ms=%llu start=%d stop=%d close=%d error=%d exit=%u "
                "final=%d xrun_before=%d xrun_after=%d calls=%u frames=%u min=%u max=%u "
                "peak=%u discarded=%u late=%u short=%u collisions=%u invalid=%u "
                "first_ns=%u reopen_us=%lld p50_us_le=%u p99_us_le=%u max_ns=%u over_budget=%u\n",
                index, static_cast<unsigned long long>(ran / 1000000), start, stop, close,
                static_cast<int32_t>(epoch.driverError.load()), epoch.reason.load(), finalSize,
                prior, after, epoch.calls.load(), epoch.frames.load(), epoch.minFrames.load(),
                epoch.maxFrames.load(), epoch.high.load(), epoch.discarded.load(), epoch.late.load(),
                epoch.shortfall.load(), epoch.collisions.load(), epoch.invalid.load(), first,
                resume, epoch.percentile(50), epoch.percentile(99), epoch.maxNs.load(),
                epoch.overBudget.load());
    return complete && start == AAUDIO_OK && stop == AAUDIO_OK && close == AAUDIO_OK &&
        epoch.driverError.load() == 0 && epoch.invalid.load() == 0 && first != Closed &&
        epoch.depth.load() == Closed && ran >= duration;
}
#else
// Host validation drives the exact render function above with guarded buffers.
bool check() {
    std::array<float, 2 * 1200 + 2> buffer{};
    Epoch old{};
    old.start(Capacity);
    for (int n : {1, 96, 192, 240, 960, 1200}) {
        buffer.fill(1);
        old.topUp(Capacity);
        if (!old.render(buffer.data() + 1, n) || buffer.front() != 1 || buffer[2*n+1] != 1)
            return false;
        for (int i = 1; i <= 2*n; ++i) if (buffer[i] != 0) return false;
    }
    if (old.shortfall != 240 || old.calls != 6 || old.minFrames != 1 || old.maxFrames != 1200)
        return false;
    if (old.render(nullptr, 192) || old.render(buffer.data(), 0) || old.invalid != 2) return false;
    old.retire(Reason::End);
    Epoch series[Transitions+1]{};
    series[0].start(Capacity);
    for (uint32_t i=0; i<Transitions; ++i) {
        auto& current=series[i];
        auto& next=series[i+1];
        if (!current.render(buffer.data(),192)) return false;
        if (i%3==0) current.retire(Reason::Focus);
        else if (i%3==1) current.fail(-899);
        else current.retire(Reason::Restart);
        next.start(Capacity);
        current.topUp(Capacity);
        buffer.fill(1);
        if (current.render(buffer.data(),192) || current.depth!=Closed ||
            current.discarded!=768 || current.late!=1 || next.depth!=Capacity) return false;
        for (int j=0;j<384;++j) if (buffer[j]!=0) return false;
    }
    if (!series[Transitions].render(buffer.data(),192)) return false;

    // Let publication and consumption overlap a real terminal exchange.
    // No ordering between an in-flight call and retirement is assumed.
    Epoch raced{};
    raced.start(384);
    Counter ready{0};
    std::thread consumer([&] {
        ++ready;
        while (raced.render(buffer.data(), 192)) {}
    });
    std::thread producer([&] {
        ++ready;
        while (raced.depth.load()!=Closed) raced.topUp(384);
        raced.topUp(Capacity);
    });
    while (ready.load()!=2) std::this_thread::yield();
    raced.fail(-899);
    producer.join();
    consumer.join();
    return raced.depth==Closed && raced.discarded<=384 && raced.late==1 &&
        raced.reason==static_cast<uint32_t>(Reason::DriverError);
}
#endif
} // namespace

#ifdef __ANDROID__
int main(int argc, char** argv) {
    if (argc != 2 || std::strcmp(argv[1], "--silence-60s") != 0) return 2;
    std::puts("requested=48000/stereo/float/shared/game/low_latency transitions=injected");
    for (uint32_t i=0; i<=Transitions; ++i) {
        if (!session(i,now())) return 1;
    }
    for (uint32_t i=0; i<=Transitions; ++i) {
        const auto code = epochs[i].driverError.load();
        if (code != 0) {
            std::printf("late_driver_error_epoch=%u error=%d\n", i, static_cast<int32_t>(code));
            return 1;
        }
    }
    std::puts("complete=1 nominal_seconds=60 transitions=20");
    return 0;
}
#else
int main() {
    if (!check()) return 1;
    std::puts("host_ok=1 transitions=20 stale_callbacks_rejected=20 short_frames=240 race=ok");
    return 0;
}
#endif
