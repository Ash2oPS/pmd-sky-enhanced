// The generated switch follows this preamble in OUT_DIR. No guest address
// ever becomes a host pointer. All C operations on guest data are unsigned.
#include <stdint.h>
#include <stddef.h>

typedef struct {
    uint32_t regs[8];
    uint32_t flags;
    uint32_t ram[RAM_WORDS];
} State;

_Static_assert(offsetof(State, flags) == 32, "flags offset");
_Static_assert(offsetof(State, ram) == 36, "ram offset");
_Static_assert(sizeof(State) == 36 + RAM_WORDS * 4, "state size");
_Static_assert(_Alignof(State) == 4, "state alignment");

static uint32_t nz(uint32_t value) {
    return (value & FLAG_N) | (value == 0 ? FLAG_Z : 0u);
}

static void add(State *s, unsigned reg, unsigned base, uint32_t imm) {
    uint32_t a = s->regs[base];
    uint32_t value = a + imm;
    uint32_t overflow = ~(a ^ imm) & (a ^ value) & FLAG_N;
    s->regs[reg] = value;
    s->flags = nz(value) | (value < a ? FLAG_C : 0u) | (overflow ? FLAG_V : 0u);
}

static void sub(State *s, unsigned reg, unsigned base, uint32_t imm) {
    uint32_t a = s->regs[base];
    uint32_t value = a - imm;
    uint32_t overflow = (a ^ imm) & (a ^ value) & FLAG_N;
    s->regs[reg] = value;
    s->flags = nz(value) | (a >= imm ? FLAG_C : 0u) | (overflow ? FLAG_V : 0u);
}

static int load(State *s, unsigned reg, unsigned base, uint32_t offset) {
    uint32_t address = s->regs[base] + offset;
    if ((address & 3u) || address / 4 >= RAM_WORDS) return 0;
    s->regs[reg] = s->ram[address / 4];
    return 1;
}

static int store(State *s, unsigned reg, unsigned base, uint32_t offset) {
    uint32_t address = s->regs[base] + offset;
    if ((address & 3u) || address / 4 >= RAM_WORDS) return 0;
    s->ram[address / 4] = s->regs[reg];
    return 1;
}

uint32_t probe_control(uint32_t x) {
    return ((x << 5) | (x >> 27)) + 17u;
}
