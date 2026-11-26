// CUDA readback of the original 376-row writer from source-bound carrier fields.
#define main frozen_role_action_main
#include "../../codex-4265/learner/device.cu"
#undef main
#include <algorithm>

namespace bound {
constexpr uint32_t TAG = 0x31444e42, ROWS = 376, CAP = 48;
struct Route { int32_t key[32]; Action source; };
struct Span { uint32_t start, end; };
struct Frame {
    uint32_t offset, length, start, end, period, question, bang, eos;
    uint32_t byte_offset, bytes;
    Span affirmed, excluded, reference;
    uint32_t role, pending;
};
struct Output {
    uint32_t polarity, entry, release, release_offset, count;
    Step steps[CAP];
};
static_assert(sizeof(Frame) == 18 * sizeof(uint32_t));
static_assert(sizeof(Output) == (5 + CAP * 13) * sizeof(uint32_t));

__host__ __device__ bool same_word(const uint8_t *text, uint32_t bytes, Span a, Span b) {
    if (a.end > bytes || b.end > bytes || a.start >= a.end || b.start >= b.end ||
        a.end - a.start != b.end - b.start) return false;
    for (uint32_t i = 0; i < a.end - a.start; ++i) {
        uint8_t x = text[a.start + i], y = text[b.start + i];
        if (x >= 'A' && x <= 'Z') x += 'a' - 'A';
        if (y >= 'A' && y <= 'Z') y += 'a' - 'A';
        if (x != y) return false;
    }
    return true;
}

// The structural reader passes the three witnessed byte ranges. No class bit,
// output token, route key or copy address is read from the ordinary trace.
__host__ __device__ uint32_t polarity(const uint8_t *text, const Frame &f) {
    if ((f.affirmed.start < f.excluded.end && f.excluded.start < f.affirmed.end) ||
        f.reference.start < f.affirmed.end || f.reference.start < f.excluded.end) return ABSENT;
    const bool a = same_word(text, f.bytes, f.affirmed, f.reference);
    const bool b = same_word(text, f.bytes, f.excluded, f.reference);
    return a == b ? ABSENT : uint32_t(a);
}

__global__ void finite_polarity(uint32_t *decisions) {
    const uint8_t words[] = "East west WEST east";
    Frame f{};
    f.bytes = sizeof(words) - 1;
    f.affirmed = {0, 4}; f.excluded = {5, 9}; f.reference = {10, 14};
    decisions[0] = polarity(words, f);
    f.reference = {15, 19};
    decisions[1] = polarity(words, f);
    f.affirmed = {5, 9};
    decisions[2] = polarity(words, f);
    f.affirmed = {0, 4}; f.reference = {5, 9};
    decisions[3] = polarity(words, f);
    f.reference = {17, 25};
    decisions[4] = polarity(words, f);
}

__global__ void run_cases(const Frame *frames, uint32_t n, const uint32_t *tape,
                          const uint8_t *text, const Row *rows, const Route *routes, Output *all) {
    const uint32_t i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i >= n) return;
    const Frame &f = frames[i];
    Output &o = all[i];
    o.polarity = polarity(text + f.byte_offset, f);
    o.entry = o.release = o.release_offset = ABSENT;
    if (o.polarity != 1 || f.role > 1) return;
    TurnCase turn{};
    turn.offset=f.offset; turn.length=f.length; turn.start=f.start; turn.end=f.end;
    turn.period=f.period; turn.other_ends[0]=f.question; turn.other_ends[1]=f.bang; turn.eos=f.eos;
    Candidate originals[2]{};
    const uint32_t base = 2 * f.role;
    if (!resolve(turn, tape, routes[base].source, originals[0]) ||
        !resolve(turn, tape, routes[base ^ 2].source, originals[1])) return;
    o.entry = base;
    Key key{};
    for (uint32_t k=0; k<32; ++k) key.instruction[k]=routes[base].key[k];
    State state{0,{ABSENT,ABSENT},ABSENT,ABSENT};
    uint32_t previous=ABSENT, previous_token=ABSENT;
    bool exact_prefix=true, active=false;
    uint32_t source_period=ABSENT;
    for (uint32_t j=0; j<CAP; ++j) {
        const auto before=state;
        const auto step=next_step(rows,ROWS,turn,tape,state,key,0,previous,previous_token);
        const auto &c=step.candidate;
        if (c.action.kind==0 || c.action.kind==ABSENT) return;
        o.steps[o.count++]=step;
        if (before.completed < 3 && c.action.kind==COPY) {
            const auto &original=originals[before.completed%2];
            active=true;
            source_period=c.period;
            exact_prefix &= same_action(c.action,original.action) && c.source==original.source &&
                            c.period==original.period && c.token==original.token;
        }
        if (before.completed<3 && state.completed!=before.completed) {
            exact_prefix &= active && c.action.kind==ADVANCE && c.source==source_period && c.token==turn.period;
            active=false;
            if (state.completed==3 && !exact_prefix) return;
            if (state.completed==3 && exact_prefix) {
                o.release_offset=j;
                if (f.pending>1) return;
                o.release=base+f.pending;
                for (uint32_t k=0; k<32; ++k) key.instruction[k]=routes[o.release].key[k];
            }
        }
        if (c.token==turn.eos) return;
    }
}

void replay(const char *input_path, const char *output_path) {
    std::ifstream input(input_path,std::ios::binary);
    const auto h=read<uint32_t>(input,4);
    if (h[0]!=TAG || !h[1] || h[1]>4096 || !h[2] || h[2]>MAX_TAPE || !h[3] ||
        h[3]>16*1024*1024) throw std::runtime_error("unexpected frame or tape dimensions");
    const auto routes=read<Route>(input,4);
    const auto rows=read<Row>(input,ROWS);
    const auto frames=read<Frame>(input,h[1]);
    const auto tape=read<uint32_t>(input,h[2]);
    const auto text=read<uint8_t>(input,h[3]);
    if (input.peek()!=std::ifstream::traits_type::eof()) throw std::runtime_error("unexpected trailer");
    for (const auto &f:frames) {
        if (f.offset>h[2] || f.length>h[2]-f.offset || f.start>f.end || f.end>f.length ||
            f.byte_offset>h[3] || f.bytes>h[3]-f.byte_offset)
            throw std::runtime_error("readback frame outside packet");
    }
    DeviceArray<Route> dr(4); dr.upload(routes);
    DeviceArray<Row> dw(ROWS); dw.upload(rows);
    DeviceArray<Frame> df(h[1]); df.upload(frames);
    DeviceArray<uint32_t> dt(h[2]); dt.upload(tape);
    DeviceArray<uint8_t> db(h[3]); db.upload(text);
    DeviceArray<Output> out(h[1]); out.clear();
    run_cases<<<(h[1]+63)/64,64>>>(df.data(),h[1],dt.data(),db.data(),dw.data(),dr.data(),out.data());
    checked(cudaGetLastError(),"launch original-source carrier readback");
    write_new(output_path,out.download());
}
}  // namespace bound

int main(int argc,char **argv) {
    try {
        if (argc==2 && std::string(argv[1])=="finite") {
            DeviceArray<uint32_t> out(5);
            bound::finite_polarity<<<1,1>>>(out.data());
            checked(cudaGetLastError(),"launch polarity controls");
            if (out.download()!=std::vector<uint32_t>{0,1,ABSENT,ABSENT,ABSENT})
                throw std::runtime_error("incorrect source polarity on finite fixture");
            std::puts("five physical polarity controls passed");
            return 0;
        }
        if (argc!=3) throw std::runtime_error("usage: bound-writer REQUEST NEW_OUTPUT");
        bound::replay(argv[1],argv[2]);
        return 0;
    } catch (const std::exception &e) {
        std::fprintf(stderr,"%s\n",e.what());
        return 1;
    }
}
