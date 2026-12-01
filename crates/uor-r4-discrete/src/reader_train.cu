// The saved question reader's TRAIN (conjunction/saved.rs Reader::train) as
// CUDA kernels: the pair rows, the count of every question form, the kept
// forms in key order, the held rows of every TRAIN reply and the rows for
// replies whose own read came up empty. Integer compares, shifts, counts and
// table reads only.
//
// Held rows are written in the host's order wherever the order can matter.
// Two replies can meet in a row only when they hold a form in common (a
// row's key starts with its form), so the host puts replies in levels: a
// reply's level is one past the highest level of an earlier reply that holds
// one of its forms. One launch writes one level, a thread a reply.
//
// Laid out for the choices of the saved M2 readers alone: no class codes, no
// suffix orders above the pair, the pair stand, slots ranked precise, a
// place answered across its forms.
#include "reader_common.cuh"

#define FORM_SEEN 8u
#define POINTER_BACK 16u
#define POINTER_AHEAD 4u
#define POINTERS_ADDED 3u
#define SLOT_EMPTY 0u
#define SLOT_LOCKED 1u
#define SLOT_READY 2u
#define PAIR_WORDS 18u
#define JOB_WORDS 9u
#define RUN_WORDS 14u
#define HISTORY 16u

// cfg: vocabulary, context, bos, eos, form slots, row slots, limit, stride,
// ladder slots, kept forms the buffer holds, count open forms.
#define CFG_CONTEXT 1
#define CFG_BOS 2
#define CFG_EOS 3
#define CFG_FORM_SLOTS 4
#define CFG_ROW_SLOTS 5
#define CFG_LIMIT 6
#define CFG_STRIDE 7
#define CFG_LADDER_SLOTS 8
#define CFG_KEPT 9
#define CFG_OPEN 10
// Forms are keyed by the trunk code of each kept token (`codes`).
#define CFG_TRUNK 11
// A copy slot stays on the place the id before was read from.
#define CFG_STAY 12
// A reader keyed by a trunk beyond a code a kept id, its tables in `keyed`:
// whether the forms are keyed by one frame, whether the reply so far is, and
// where in `keyed` stand the step frames of each id, the composition table,
// and one code an id for an id of the reply so far, for the tail, for a
// pointer's word, for the ids a pointer's stand compares and for the two ids
// a pair row is addressed by (NONE: that key holds the id itself).
#define CFG_FRAME 13
#define CFG_FRAMED_HISTORY 14
#define CFG_STEPS 15
#define CFG_COMPOSE 16
#define CFG_HISTORY_CODES 17
#define CFG_TAIL_CODES 18
#define CFG_WORD_CODES 19
#define CFG_STAND_CODES 20
#define CFG_PAIR_CODES 21
// An id read from a place stands in the reply so far as itself where the
// rows say it at least as often as they read it (Reads::named).
#define CFG_NAMED 22
// The reply's own last ids a pointer may also anchor on, and whether they are
// tried before the ids of the question (Asked::with_reply_anchors).
#define CFG_REPLY 23
#define CFG_REPLY_FIRST 24
// A token read from a place is read from the place after the last copied
// one where that place holds it (Reads::carry).
#define CFG_CARRY 25
// As carry, only where the row holds a next-token slot (Reads::carry_held).
#define CFG_CARRY_HELD 26
// A pointer gives way to the row's next-token read where that names another
// token (Reads::next_first, bit 0), not where the pointer names the end under
// bit 1 (Reads::next_keeps_end), nor where a trusted token slot names its id
// under bit 2 (Reads::next_keeps_token).
#define CFG_NEXT_FIRST 27

// flags: the form table is full, the row table is full, more forms were kept
// than the buffer holds, a prompt is longer than its work row.
#define FLAG_FORMS 0
#define FLAG_ROWS 1
#define FLAG_KEPT 2
#define FLAG_WORK 3

struct Trunk {
    const u32* steps;
    const u32* compose;
    const u32* history;
    const u32* tail;
    const u32* words;
    const u32* stands;
    const u32* pairs;
    u32 frame;
    u32 framed_history;
};

__device__ static const u32* trunk_table(const u32* cfg, const u32* keyed, u32 which) {
    return cfg[which] != NONE ? keyed + cfg[which] : 0;
}

__device__ static Trunk trunk_of(const u32* cfg, const u32* keyed) {
    Trunk trunk;
    trunk.steps = trunk_table(cfg, keyed, CFG_STEPS);
    trunk.compose = trunk_table(cfg, keyed, CFG_COMPOSE);
    trunk.history = trunk_table(cfg, keyed, CFG_HISTORY_CODES);
    trunk.tail = trunk_table(cfg, keyed, CFG_TAIL_CODES);
    trunk.words = trunk_table(cfg, keyed, CFG_WORD_CODES);
    trunk.stands = trunk_table(cfg, keyed, CFG_STAND_CODES);
    trunk.pairs = trunk_table(cfg, keyed, CFG_PAIR_CODES);
    // A frame is read only where its two tables are laid out.
    bool laid = trunk.steps && trunk.compose;
    trunk.frame = laid && cfg[CFG_FRAME] ? 1u : 0u;
    trunk.framed_history = laid && cfg[CFG_FRAMED_HISTORY] ? 1u : 0u;
    return trunk;
}

__device__ static u32 hash_words(const u32* key, u32 width) {
    u32 hash = 2166136261u;
    for (u32 word = 0; word < width; ++word) {
        hash = (hash ^ key[word]) * 16777619u;
    }
    hash ^= hash >> 15;
    hash *= 0x2c1b3c6du;
    hash ^= hash >> 12;
    return hash;
}

// The slot of `key` in an open-addressed table of `capacity` (a power of
// two) slots; with `insert` a missing key claims the first empty slot. A
// claimed slot is locked while its key is written. NONE: the key is absent,
// or the table is full.
__device__ static u32 slot_of(u32* state, u32* keys, u32 capacity, u32 width, const u32* key,
                              bool insert) {
    u32 mask = capacity - 1u;
    u32 slot = hash_words(key, width) & mask;
    for (u32 probe = 0; probe < capacity; ++probe) {
        u32 held = ((volatile u32*)state)[slot];
        if (held == SLOT_EMPTY) {
            if (!insert) {
                return NONE;
            }
            held = atomicCAS(state + slot, SLOT_EMPTY, SLOT_LOCKED);
            if (held == SLOT_EMPTY) {
                u32* at = keys + (u64)slot * width;
                for (u32 word = 0; word < width; ++word) {
                    at[word] = key[word];
                }
                __threadfence();
                atomicExch(state + slot, SLOT_READY);
                return slot;
            }
        }
        while (held == SLOT_LOCKED) {
            held = ((volatile u32*)state)[slot];
        }
        // The key is read only after the slot was seen ready, and as volatile
        // loads: a plain load may be moved ahead of the wait above, and then
        // compares against a key another thread is still writing.
        const volatile u32* at = keys + (u64)slot * width;
        bool same = true;
        for (u32 word = 0; word < width; ++word) {
            u32 theirs = at[word];
            same = same && theirs == key[word];
        }
        if (same) {
            return slot;
        }
        slot = (slot + 1u) & mask;
    }
    return NONE;
}

// The asked turn before a reply at `start`: the ids after the latest EOS, at
// most thirty (Asked::turn). Returns its first place.
__device__ static u32 turn_first(const u32* tok, u32 start, u32 context, u32 bos, u32 eos) {
    u32 floor = window_floor(tok, start, context, bos);
    u32 low = start > FORM_TOKENS ? start - FORM_TOKENS : 0u;
    if (low < floor) {
        low = floor;
    }
    for (u32 place = start; place > low;) {
        --place;
        if (tok[place] == eos) {
            return place + 1u;
        }
    }
    return low;
}

// The whole asked turn when more of it is left out than a gap holds
// (Asked::long_turn). Returns its first place, NONE for a short turn.
__device__ static u32 long_first(const u32* tok, u32 start, u32 context, u32 bos, u32 eos) {
    u32 floor = window_floor(tok, start, context, bos);
    u32 first = floor;
    for (u32 place = start; place > floor;) {
        --place;
        if (tok[place] == eos) {
            first = place + 1u;
            break;
        }
    }
    if (first < start && tok[first] == bos) {
        ++first;
    }
    return start - first > (u32)OPEN_HEAD_LEAST + FORM_GAP ? first : NONE;
}

__device__ static void count_form(const u32* cfg, u32* state, u32* keys, u32* counts, u32* flags,
                                  const u32* key) {
    u32 slot = slot_of(state, keys, cfg[CFG_FORM_SLOTS], FORM_WORDS, key, true);
    if (slot == NONE) {
        flags[FLAG_FORMS] = 1u;
        return;
    }
    atomicAdd(counts + slot, 1u);
}

// First pass (Asked::count): a thread a reply counts every form of its turn.
extern "C" __global__ void train_count(const u32* cfg, const u32* tok, const u32* run_start,
                                       const u32* trunk_codes, const u32* keyed, u32* state, u32* keys,
                                       u32* counts, u32* flags, u32 runs) {
    u32 run = blockIdx.x * blockDim.x + threadIdx.x;
    if (run >= runs) {
        return;
    }
    u32 start = run_start[run];
    u32 first = turn_first(tok, start, cfg[CFG_CONTEXT], cfg[CFG_BOS], cfg[CFG_EOS]);
    const u32* turn = tok + first;
    u32 len = start - first;
    u32 key[FORM_WORDS];
    Trunk trunk = trunk_of(cfg, keyed);
    const u32* codes = trunk.frame ? trunk.steps : (cfg[CFG_TRUNK] ? trunk_codes : 0);
    const u32* compose = trunk.frame ? trunk.compose : 0;
    u32 mark = (cfg[CFG_TRUNK] || trunk.frame) ? TRUNK_FORM : 0u;
    form_key(turn, 0u, 0u, len, codes, 0u, mark, key, compose);
    count_form(cfg, state, keys, counts, flags, key);
    u32 longest = len < FORM_GAP ? len : FORM_GAP;
    for (u32 gap = 1; gap <= longest; ++gap) {
        for (u32 at = 0; at + gap <= len; ++at) {
            form_key(turn, at, at + gap, len, codes, at, gap | mark, key, compose);
            count_form(cfg, state, keys, counts, flags, key);
        }
    }
    if (!cfg[CFG_OPEN]) {
        return;
    }
    u32 whole = long_first(tok, start, cfg[CFG_CONTEXT], cfg[CFG_BOS], cfg[CFG_EOS]);
    if (whole == NONE) {
        return;
    }
    u32 all = start - whole;
    for (u32 head = OPEN_HEAD_LEAST; head <= (u32)OPEN_HEAD; ++head) {
        for (u32 tail = 0; tail <= (u32)OPEN_TAIL; ++tail) {
            if (head + tail + FORM_GAP < all) {
                form_key(tok + whole, head, all - tail, all, codes, head, OPEN_FORM | tail | mark,
                         key, compose);
                count_form(cfg, state, keys, counts, flags, key);
            }
        }
    }
}

// The forms seen at least eight times, in no order (Asked::seal, first half).
extern "C" __global__ void train_keep(const u32* cfg, const u32* state, const u32* keys,
                                      const u32* counts, u32* kept, u32* kept_count, u32* flags) {
    u32 slot = blockIdx.x * blockDim.x + threadIdx.x;
    if (slot >= cfg[CFG_FORM_SLOTS] || state[slot] != SLOT_READY || counts[slot] < FORM_SEEN) {
        return;
    }
    u32 at = atomicAdd(kept_count, 1u);
    if (at >= cfg[CFG_KEPT]) {
        flags[FLAG_KEPT] = 1u;
        return;
    }
    for (u32 word = 0; word < FORM_WORDS; ++word) {
        kept[(u64)at * FORM_WORDS + word] = keys[(u64)slot * FORM_WORDS + word];
    }
}

// Each kept form's id is the number of kept forms below it (Asked::seal,
// second half): the forms land in key order.
extern "C" __global__ void train_rank(const u32* kept, u32* forms, u32 kept_count) {
    u32 mine = blockIdx.x * blockDim.x + threadIdx.x;
    if (mine >= kept_count) {
        return;
    }
    const u32* key = kept + (u64)mine * FORM_WORDS;
    u32 below = 0;
    for (u32 other = 0; other < kept_count; ++other) {
        const u32* row = kept + (u64)other * FORM_WORDS;
        for (u32 word = 0; word < FORM_WORDS; ++word) {
            if (row[word] != key[word]) {
                below += row[word] < key[word] ? 1u : 0u;
                break;
            }
        }
    }
    for (u32 word = 0; word < FORM_WORDS; ++word) {
        forms[(u64)below * FORM_WORDS + word] = key[word];
    }
}

// The kept forms a reply is written under: its token forms (count, six ids)
// and its open forms (count, six ids). Asked::held, Asked::held_open.
extern "C" __global__ void train_forms(const u32* cfg, const u32* tok, const u32* run_start,
                                       const u32* trunk_codes, const u32* keyed, const u32* forms,
                                       u32* out, u32 form_count, u32 runs) {
    u32 run = blockIdx.x * blockDim.x + threadIdx.x;
    if (run >= runs) {
        return;
    }
    u32 start = run_start[run];
    u32* mine = out + (u64)run * RUN_WORDS;
    u32 first = turn_first(tok, start, cfg[CFG_CONTEXT], cfg[CFG_BOS], cfg[CFG_EOS]);
    Trunk trunk = trunk_of(cfg, keyed);
    const u32* codes = trunk.frame ? trunk.steps : (cfg[CFG_TRUNK] ? trunk_codes : 0);
    const u32* compose = trunk.frame ? trunk.compose : 0;
    u32 mark = (cfg[CFG_TRUNK] || trunk.frame) ? TRUNK_FORM : 0u;
    mine[0] = held_forms(tok + first, start - first, codes, mark, forms, form_count, mine + 1,
                         compose);
    u32 whole = long_first(tok, start, cfg[CFG_CONTEXT], cfg[CFG_BOS], cfg[CFG_EOS]);
    mine[7] = whole == NONE ? 0u
                            : open_forms(tok + whole, start - whole, codes, mark, forms,
                                         form_count, mine + 8, compose);
}

struct Rows {
    u32* state;
    u32* keys;
    u32* slots;
    u32 capacity;
};

// The reply so far as a held row sees it (History): the last sixteen
// symbols, a run of copied ids as one, and the place the last id was copied
// from.
struct Hist {
    u32 symbol[HISTORY];
    u32 count;
    u32 last;
    // Every symbol the reply has had, up to 0xFFFF, and the frames the trunk
    // holds after its ids that were not copied (read only where the reply so
    // far is keyed by a frame).
    u32 total;
    u32 frames[4];
};

__device__ static void hist_start(Hist& hist) {
    hist.count = 0u;
    hist.last = NONE;
    hist.total = 0u;
    for (u32 block = 0; block < 4u; ++block) {
        hist.frames[block] = 0u;
    }
}

__device__ static bool hist_copying(const Hist& hist) {
    return hist.count > 0u && hist.symbol[hist.count - 1u] == COPIED;
}

__device__ static void hist_add(Hist& hist, u32 symbol, const Trunk& trunk) {
    if (hist.total < 0xFFFFu) {
        ++hist.total;
    }
    if (trunk.framed_history && symbol != COPIED) {
        frame_step(hist.frames, trunk.steps[symbol], trunk.compose);
    }
    if (hist.count == HISTORY) {
        for (u32 place = 1; place < HISTORY; ++place) {
            hist.symbol[place - 1u] = hist.symbol[place];
        }
        hist.count = HISTORY - 1u;
    }
    hist.symbol[hist.count++] = symbol;
}

// `named`: an id read from a place stands as itself, unless it carries a
// copied run on (History::push).
__device__ static void hist_push(Hist& hist, u32 token, u32 source, const Trunk& trunk,
                                 bool named = false) {
    if (source == NONE) {
        hist_add(hist, token, trunk);
    } else {
        bool follows = hist.last != NONE && hist.last + 1u == source;
        bool run = hist_copying(hist) && follows;
        if (named && !run) {
            hist_add(hist, token, trunk);
        } else if (!run) {
            hist_add(hist, COPIED, trunk);
        }
    }
    hist.last = source;
}

// Thirteen bits a symbol under a leading one, eight symbols a word, an id as
// the reader's stand codes it. Keyed by a frame, it is the frame the trunk
// holds after the reply's ids that were not copied, under the count of
// symbols and a mark of which of the last sixteen were copied runs
// (History::address).
__device__ static void hist_address(const Hist& hist, const Trunk& trunk, u32* history) {
    for (u32 word = 0; word < 8u; ++word) {
        history[word] = (word % 4u == 3u) ? 1u : 0u;
    }
    if (trunk.framed_history) {
        u32 copied = 0u;
        for (u32 place = 0; place < hist.count; ++place) {
            copied = (copied << 1u) | (hist.symbol[place] == COPIED ? 1u : 0u);
        }
        history[1] = 1u;
        history[2] = (hist.total << 8u) | (copied >> 8u);
        history[3] = ((copied & 0xFFu) << 24u) | frame_word(hist.frames);
        return;
    }
    for (u32 place = 0; place < hist.count; ++place) {
        u32 symbol = hist.symbol[place];
        if (trunk.history && symbol != COPIED) {
            symbol = trunk.history[symbol];
        }
        push_bits(history + 4u * (place / 8u), 13u, symbol);
    }
}

__device__ static void row_key(u32 form, u32 empty, u32 tail, const u32* history, u32* key) {
    key[0] = form;
    key[1] = empty;
    key[2] = tail;
    for (u32 word = 0; word < 8u; ++word) {
        key[3u + word] = history[word];
    }
}

// The best-standing answer of the held forms' rows of one key; the earlier
// form keeps a tie (Asked::answer, `first` under across).
__device__ static Answer held_answer(const Rows& rows, const u32* held, u32 held_count,
                                     const u32* history, u32 tail, u32 empty, const Place& at,
                                     u32* missed) {
    Answer best;
    best.found = 0;
    u32 key[KEY_WORDS];
    for (u32 index = 0; index < held_count; ++index) {
        row_key(held[index], empty, tail, history, key);
        u32 found = slot_of(rows.state, rows.keys, rows.capacity, KEY_WORDS, key, false);
        if (found == NONE) {
            continue;
        }
        Answer answer = row_answer(rows.slots + (u64)found * ROW_WORDS, at, missed);
        if (!answer.found) {
            continue;
        }
        answer.index = index;
        bool beats = true;
        if (best.found) {
            u64 left = answer.right * best.spoke;
            u64 right = best.right * answer.spoke;
            beats = left != right ? left > right : best.is_token > answer.is_token;
        }
        if (beats) {
            best = answer;
        }
    }
    return best;
}

// The held answer at a place: the rows for an empty read first when asked
// for, each time the place's own row and then the row every copied id shares.
__device__ static Answer place_answer(const Rows& rows, const u32* held, u32 held_count,
                                      const u32* history, u32 own, u32 shared, bool has_shared,
                                      u32 empty, const Place& at, u32* missed) {
    Answer answer;
    answer.found = 0;
    for (u32 pass = empty ? 1u : 0u;; --pass) {
        answer = held_answer(rows, held, held_count, history, own, pass, at, missed);
        if (!answer.found && has_shared) {
            answer = held_answer(rows, held, held_count, history, shared, pass, at, missed);
        }
        if (answer.found || pass == 0u) {
            break;
        }
    }
    return answer;
}

// Whether `token`, read from a place here, stands in the reply so far as its
// own id (Asked::named_here): counted over every row the place reads under
// its own tail, the rows kept for an empty read too when they are read, a
// token slot for it was right at least as often as the rows' reads that name
// it here (HeldRow::said).
__device__ static bool named_here(const Rows& rows, const u32* held, u32 held_count,
                                  const u32* history, u32 tail, u32 empty, const Place& at,
                                  u32 token) {
    u64 said = 0;
    u64 read = 0;
    u32 key[KEY_WORDS];
    for (u32 pass = empty ? 1u : 0u;; --pass) {
        for (u32 index = 0; index < held_count; ++index) {
            row_key(held[index], pass, tail, history, key);
            u32 found = slot_of(rows.state, rows.keys, rows.capacity, KEY_WORDS, key, false);
            if (found == NONE) {
                continue;
            }
            const u32* row = rows.slots + (u64)found * ROW_WORDS;
            u32 own = 0;
            u32 best = 0;
            for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
                const u32* entry = row + slot * SLOT_WORDS;
                if (entry[5] == 0u) {
                    continue;
                }
                if (entry[0] == 1u) {
                    if (entry[4] == token) {
                        own = entry[5];
                    }
                    continue;
                }
                Named named = name(entry, at);
                if (named.ok && named.token == token && entry[5] > best) {
                    best = entry[5];
                }
            }
            said += own;
            read += best;
        }
        if (pass == 0u) {
            break;
        }
    }
    return said > 0u && said >= read;
}

// A new slot: the first unused one; with none unused the weakest (the
// highest slot on a tie) loses a count and is taken when it reaches zero
// (HeldRow::insert).
__device__ static void row_insert(u32* row, const u32* entry) {
    u32 at = NONE;
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        if (row[slot * SLOT_WORDS + 5u] == 0u) {
            at = slot;
            break;
        }
    }
    if (at == NONE) {
        u32 weakest = MAX_SLOTS - 1u;
        for (u32 slot = MAX_SLOTS - 1u; slot > 0u;) {
            --slot;
            if (row[slot * SLOT_WORDS + 5u] < row[weakest * SLOT_WORDS + 5u]) {
                weakest = slot;
            }
        }
        row[weakest * SLOT_WORDS + 5u] -= 1u;
        if (row[weakest * SLOT_WORDS + 5u] != 0u) {
            return;
        }
        at = weakest;
    }
    u32* slot = row + at * SLOT_WORDS;
    for (u32 field = 0; field < 5u; ++field) {
        slot[field] = entry[field];
    }
    slot[5] = 1u;
    slot[6] = 0u;
}

__device__ static bool names(const u32* entry, const Place& at, u32 target) {
    Named named = name(entry, at);
    return named.ok && named.token == target;
}

// An id as a pointer's stand compares it (Stand::one under KEY_STAND).
__device__ static u32 stood(const Place& at, u32 id) {
    return at.stands ? at.stands[id] : id;
}

// The pointer of this back, ahead and width that reads `target` here, bound
// to the id before it (Entry::pointer under the pair stand).
__device__ static bool pointer_to(const Place& at, u32 back, u32 ahead, u32 wide, u32 target,
                                  u32* entry) {
    const u32* tok = at.tok;
    u32 anchor;
    if (back >= REPLY_ANCHOR) {
        // The reply's own id `back - REPLY_ANCHOR` places before its end
        // (anchor_place); never an id of the question.
        u32 behind = back - REPLY_ANCHOR;
        if (at.len < 1u + behind) {
            return false;
        }
        anchor = at.len - 1u - behind;
        if (anchor < at.start) {
            return false;
        }
    } else {
        if (at.start < 1u + back) {
            return false;
        }
        anchor = at.start - 1u - back;
    }
    u32 low = at.floor + wide;
    u32 before = 0u;
    if (ahead == 0u) {
        if (anchor < low) {
            return false;
        }
    } else {
        u32 stand = NONE;
        for (u32 place = anchor; place > low;) {
            --place;
            if (place + ahead >= anchor || stood(at, tok[place]) != stood(at, tok[anchor])) {
                continue;
            }
            if (wide && stood(at, tok[place - 1u]) != stood(at, tok[anchor - 1u])) {
                continue;
            }
            if (tok[place + ahead] == target) {
                stand = place;
                break;
            }
        }
        if (stand == NONE) {
            return false;
        }
        before = tok[stand + ahead - 1u];
        if (at.words) {
            before = at.words[before];
        }
    }
    entry[0] = 2u;
    entry[1] = back;
    entry[2] = ahead;
    entry[3] = wide;
    entry[4] = before;
    return true;
}

// The pointers one output error adds at a place: the first three, by back,
// then ahead, the wide one first, that read the target.
// `reply` of the reply's own last ids are anchored on as well, before the
// ids of the question where `reply_first` (Stand::pointer_backs).
struct Pointers {
    u32 ready;
    u32 count;
    u32 reply;
    u32 reply_first;
    u32 entry[POINTERS_ADDED][5];
};

__device__ static void pointers_at(const Place& at, u32 target, Pointers& found) {
    found.ready = 1u;
    found.count = 0u;
    for (u32 turn = 0; turn < POINTER_BACK + found.reply; ++turn) {
        u32 back;
        if (found.reply_first) {
            back = turn < found.reply ? REPLY_ANCHOR + turn : turn - found.reply;
        } else {
            back = turn < POINTER_BACK ? turn : REPLY_ANCHOR + (turn - POINTER_BACK);
        }
        for (u32 ahead = 0; ahead <= POINTER_AHEAD; ++ahead) {
            for (u32 narrow = 0; narrow < 2u; ++narrow) {
                u32 wide = 1u - narrow;
                if (ahead == 0u && wide) {
                    continue;
                }
                u32* entry = found.entry[found.count];
                if (!pointer_to(at, back, ahead, wide, target, entry)) {
                    continue;
                }
                if (!names(entry, at, target)) {
                    continue;
                }
                if (++found.count == POINTERS_ADDED) {
                    return;
                }
            }
        }
    }
}

// Every slot that names the target grows and every other slot that names
// anything is marked wrong. When none names it the id and each read that
// names it are added (HeldRow::take, precise, not explain).
__device__ static void row_take(u32* row, const Place& at, u32 target, Pointers& pointers) {
    bool hit = false;
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        u32* entry = row + slot * SLOT_WORDS;
        if (entry[5] == 0u) {
            continue;
        }
        Named named = name(entry, at);
        if (!named.ok) {
            continue;
        }
        if (named.token == target) {
            if (entry[5] != 0xFFFFFFFFu) {
                entry[5] += 1u;
            }
            hit = true;
        } else if (entry[6] != 0xFFFFFFFFu) {
            entry[6] += 1u;
        }
    }
    if (hit) {
        return;
    }
    u32 entry[5] = {1u, 0u, 0u, 0u, target};
    row_insert(row, entry);
    for (u32 kind = 3u; kind <= 4u; ++kind) {
        u32 read[5] = {kind, 0u, 0u, 0u, 0u};
        if (names(read, at, target)) {
            row_insert(row, read);
        }
    }
    if (!pointers.ready) {
        pointers_at(at, target, pointers);
    }
    for (u32 index = 0; index < pointers.count; ++index) {
        row_insert(row, pointers.entry[index]);
    }
}

// The place the first ranked live copying slot read `target` from
// (HeldRow::source_of with a least count of one).
__device__ static u32 row_source(const u32* row, const Place& at, u32 target) {
    u32 order[MAX_SLOTS];
    u32 live = rank(row, order);
    for (u32 turn = 0; turn < live; ++turn) {
        Named named = name(row + order[turn] * SLOT_WORDS, at);
        if (named.ok && named.token == target && named.source != NONE) {
            // Under carry the next-token read's place goes first where it
            // names the same id; under carry_held only where the row holds a
            // next-token slot.
            bool carry = at.carry != 0u || (at.carry_held != 0u && holds_next(row, 1u));
            if (carry && at.cursor != NONE && at.cursor + 1u < at.start &&
                at.tok[at.cursor + 1u] == target) {
                return at.cursor + 1u;
            }
            return named.source;
        }
    }
    return NONE;
}

// The tails of a place's own row and, after a copied id, of the shared row
// (History::tails over Place::ahead).
__device__ static void tails(const Hist& hist, const Place& at, const Trunk& trunk, u32* own,
                             u32* shared, bool* has_shared) {
    bool has_ahead = at.cursor != NONE && at.cursor + 1u < at.start;
    bool copying = hist_copying(hist);
    *own = AT_START;
    *shared = 0u;
    *has_shared = false;
    if (copying && has_ahead) {
        u32 ahead = at.tok[at.cursor + 1u];
        *own = trunk.tail ? trunk.tail[ahead] : ahead;
        *shared = AFTER_COPY;
        *has_shared = true;
    } else if (copying) {
        *own = AFTER_COPY;
    }
}

// Second and third pass (Asked::write_forms): the thread's reply is written
// under its forms, place by place, each place read before it is written.
// jobs: start, end, form count, six form ids. `order` lists the level's jobs.
extern "C" __global__ void train_write(const u32* cfg, const u32* tok, const u32* jobs,
                                       const u32* order, const u32* keyed, u32* state, u32* keys, u32* slots,
                                       u32* flags, u32 first, u32 count, u32 empty) {
    u32 mine = blockIdx.x * blockDim.x + threadIdx.x;
    if (mine >= count) {
        return;
    }
    const u32* job = jobs + (u64)order[first + mine] * JOB_WORDS;
    u32 start = job[0];
    u32 end = job[1];
    u32 held_count = job[2];
    const u32* held = job + 3;
    Rows rows;
    rows.state = state;
    rows.keys = keys;
    rows.slots = slots;
    rows.capacity = cfg[CFG_ROW_SLOTS];
    Trunk trunk = trunk_of(cfg, keyed);
    Hist hist;
    hist_start(hist);
    u32 cursor = NONE;
    for (u32 position = start; position < end; ++position) {
        u32 target = tok[position];
        Place at;
        at.tok = tok;
        at.len = position;
        at.floor = window_floor(tok, position, cfg[CFG_CONTEXT], cfg[CFG_BOS]);
        at.start = start;
        at.cursor = cursor;
        at.stay = cfg[CFG_STAY];
        at.carry = cfg[CFG_CARRY];
        at.carry_held = cfg[CFG_CARRY_HELD];
        at.next_first = cfg[CFG_NEXT_FIRST];
        at.eos = cfg[CFG_EOS];
        at.words = trunk.words;
        at.stands = trunk.stands;
        u32 own;
        u32 shared;
        bool has_shared;
        tails(hist, at, trunk, &own, &shared, &has_shared);
        u32 history[8];
        hist_address(hist, trunk, history);
        u32 unused = 0u;
        Answer read = place_answer(rows, held, held_count, history, own, shared, has_shared,
                                   empty, at, &unused);
        Pointers pointers;
        pointers.ready = 0u;
        pointers.count = 0u;
        pointers.reply = cfg[CFG_REPLY];
        pointers.reply_first = cfg[CFG_REPLY_FIRST];
        u32 written = NONE;
        u32 key[KEY_WORDS];
        for (u32 index = 0; index < held_count; ++index) {
            for (u32 which = 0; which < (has_shared ? 2u : 1u); ++which) {
                row_key(held[index], empty, which ? shared : own, history, key);
                u32 slot = slot_of(state, keys, rows.capacity, KEY_WORDS, key, true);
                if (slot == NONE) {
                    flags[FLAG_ROWS] = 1u;
                    return;
                }
                u32* row = slots + (u64)slot * ROW_WORDS;
                row_take(row, at, target, pointers);
                if (written == NONE) {
                    written = row_source(row, at, target);
                }
            }
        }
        cursor = read.found && read.named.token == target ? read.named.source : written;
        // Read after the rows took the target, as the host reads it.
        bool as_token = cfg[CFG_NAMED] && cursor != NONE &&
                        named_here(rows, held, held_count, history, own, empty, at, target);
        hist_push(hist, target, cursor, trunk, as_token);
    }
}

// An id as a pair row is addressed by it (`pairs`: one code an id, or none).
__device__ static u32 paired(const u32* pairs, u32 id) {
    return pairs ? pairs[id] : id;
}

// The exact copy read on the window [floor, len), the pair compared as the
// pair rows hold it (copy_coded).
__device__ static u32 copy_read(const u32* tok, u32 floor, u32 len, const u32* pairs) {
    if (len - floor < 3u) {
        return NONE;
    }
    u32 last = len - 1u;
    u32 near = paired(pairs, tok[last]);
    u32 far = paired(pairs, tok[last - 1u]);
    for (u32 place = last; place > floor + 1u;) {
        --place;
        if (paired(pairs, tok[place - 1u]) == far && paired(pairs, tok[place]) == near) {
            return tok[place + 1u];
        }
    }
    return NONE;
}

// The pointer with the largest count, the earliest slot on a tie (Row::output).
// A pair row: eight pointers, eight counts, two trust counts.
__device__ static u32 pair_output(const u32* row) {
    u32 best = NONE;
    u32 most = 0u;
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        if (row[MAX_SLOTS + slot] > most) {
            most = row[MAX_SLOTS + slot];
            best = slot;
        }
    }
    return best == NONE ? NONE : row[best];
}

// The pair rows (Ladder::write with no order above the pair): a thread a
// pair replays that pair's TRAIN targets in stream order. Each target judges
// the row against the copy read, then the row takes it.
extern "C" __global__ void train_pairs(const u32* cfg, const u32* tok, const u32* offsets,
                                       const u32* positions, const u32* keyed, u32* pair_rows,
                                       u32 pairs) {
    u32 pair = blockIdx.x * blockDim.x + threadIdx.x;
    if (pair >= pairs) {
        return;
    }
    const u32* pair_codes = trunk_table(cfg, keyed, CFG_PAIR_CODES);
    u32 ladder_slots = cfg[CFG_LADDER_SLOTS];
    u32 row[PAIR_WORDS];
    for (u32 word = 0; word < PAIR_WORDS; ++word) {
        row[word] = 0u;
    }
    bool held = false;
    for (u32 index = offsets[pair]; index < offsets[pair + 1u]; ++index) {
        u32 position = positions[index];
        u32 target = tok[position];
        if (!held) {
            row[0] = target;
            row[MAX_SLOTS] = 1u;
            held = true;
            continue;
        }
        u32 floor = window_floor(tok, position, cfg[CFG_CONTEXT], cfg[CFG_BOS]);
        u32 copy = copy_read(tok, floor, position, pair_codes);
        u32 output = pair_output(row);
        if (copy != NONE && output != NONE && copy != output) {
            u32 side = copy == target ? 0u : (output == target ? 1u : NONE);
            if (side != NONE && row[2u * MAX_SLOTS + side] != 0xFFFFFFFFu) {
                row[2u * MAX_SLOTS + side] += 1u;
            }
        }
        // Row::take.
        bool grew = false;
        for (u32 slot = 0; slot < ladder_slots; ++slot) {
            if (row[MAX_SLOTS + slot] > 0u && row[slot] == target) {
                if (row[MAX_SLOTS + slot] != 0xFFFFFFFFu) {
                    row[MAX_SLOTS + slot] += 1u;
                }
                grew = true;
                break;
            }
        }
        if (grew) {
            continue;
        }
        bool full = true;
        for (u32 slot = 0; slot < ladder_slots; ++slot) {
            full = full && row[MAX_SLOTS + slot] > 0u;
        }
        if (full) {
            for (u32 slot = 0; slot < ladder_slots; ++slot) {
                row[MAX_SLOTS + slot] -= 1u;
            }
        }
        for (u32 slot = 0; slot < ladder_slots; ++slot) {
            if (row[MAX_SLOTS + slot] == 0u) {
                row[slot] = target;
                row[MAX_SLOTS + slot] = 1u;
                break;
            }
        }
    }
    for (u32 word = 0; word < PAIR_WORDS; ++word) {
        pair_rows[(u64)pair * PAIR_WORDS + word] = row[word];
    }
}

// The next id after the window [floor, len) from the pair row and the copy
// read (Ladder::next with no order above the pair). NONE: nothing answers.
__device__ static u32 ladder_next(const u32* tok, u32 floor, u32 len, const u32* pair_keys,
                                  const u32* pair_rows, u32 pairs, const u32* pair_codes) {
    u32 copy = copy_read(tok, floor, len, pair_codes);
    const u32* row = 0;
    if (len - floor >= 2u) {
        u32 key = paired(pair_codes, tok[len - 2u]) * 4096u + paired(pair_codes, tok[len - 1u]);
        u32 found = find(pair_keys, pairs, 1u, &key);
        if (found != NONE) {
            row = pair_rows + (u64)found * PAIR_WORDS;
        }
    }
    u32 output = row ? pair_output(row) : NONE;
    if (output == NONE) {
        return copy;
    }
    if (copy == NONE || copy == output) {
        return output;
    }
    return row[2u * MAX_SLOTS] > row[2u * MAX_SLOTS + 1u] ? copy : output;
}

// Before the third pass (Asked::write_empty over Asked::generate): a thread a
// job replies to its own TRAIN prompt from the rows of the second pass and
// reports whether any place met an empty read. work: one row of `stride` ids
// a job. out: 1 where a read came up empty.
extern "C" __global__ void train_missed(const u32* cfg, const u32* tok, const u32* jobs,
                                        const u32* keyed, u32* state, u32* keys, u32* slots, const u32* pair_keys,
                                        const u32* pair_rows, u32* work, u32* out, u32* flags,
                                        u32 pairs, u32 job_count) {
    u32 mine = blockIdx.x * blockDim.x + threadIdx.x;
    if (mine >= job_count) {
        return;
    }
    const u32* job = jobs + (u64)mine * JOB_WORDS;
    u32 held_count = job[2];
    const u32* held = job + 3;
    u32 context = cfg[CFG_CONTEXT];
    u32 bos = cfg[CFG_BOS];
    u32 eos = cfg[CFG_EOS];
    u32 limit = cfg[CFG_LIMIT];
    // The reader sees the prompt's own window, not the stream before it.
    u32 from = window_floor(tok, job[0], context, bos);
    u32 start = job[0] - from;
    out[mine] = 0u;
    if (start + limit > cfg[CFG_STRIDE]) {
        flags[FLAG_WORK] = 1u;
        return;
    }
    u32* reply = work + (u64)mine * cfg[CFG_STRIDE];
    for (u32 place = 0; place < start; ++place) {
        reply[place] = tok[from + place];
    }
    Rows rows;
    rows.state = state;
    rows.keys = keys;
    rows.slots = slots;
    rows.capacity = cfg[CFG_ROW_SLOTS];
    Trunk trunk = trunk_of(cfg, keyed);
    Hist hist;
    hist_start(hist);
    u32 cursor = NONE;
    u32 missed = 0u;
    u32 len = start;
    while (len - start < limit) {
        Place at;
        at.tok = reply;
        at.len = len;
        at.floor = window_floor(reply, len, context, bos);
        at.start = start;
        at.cursor = cursor;
        at.stay = cfg[CFG_STAY];
        at.carry = cfg[CFG_CARRY];
        at.carry_held = cfg[CFG_CARRY_HELD];
        at.next_first = cfg[CFG_NEXT_FIRST];
        at.eos = cfg[CFG_EOS];
        at.words = trunk.words;
        at.stands = trunk.stands;
        u32 own;
        u32 shared;
        bool has_shared;
        tails(hist, at, trunk, &own, &shared, &has_shared);
        u32 history[8];
        hist_address(hist, trunk, history);
        Answer answer = place_answer(rows, held, held_count, history, own, shared, has_shared, 0u,
                                     at, &missed);
        u32 token;
        if (answer.found) {
            token = answer.named.token;
            cursor = answer.named.source;
        } else {
            token = ladder_next(reply, at.floor, len, pair_keys, pair_rows, pairs, trunk.pairs);
            if (token == NONE) {
                break;
            }
            cursor = NONE;
        }
        bool as_token = cfg[CFG_NAMED] && cursor != NONE &&
                        named_here(rows, held, held_count, history, own, 0u, at, token);
        hist_push(hist, token, cursor, trunk, as_token);
        reply[len++] = token;
        if (token == eos) {
            break;
        }
    }
    out[mine] = missed;
}

// ---------------------------------------------------------------------------
// The order-free TRAIN (conjunction/free.rs). Every reply of a pass is counted
// against the held rows of the pass before, so no launch depends on the order
// of its threads: a slot is offered by atomic adds, a row keeps the eight
// slots offered most often by atomic maxima, and kept slots are counted right
// and wrong by atomic adds.

// An offer's key: the row's key, then the slot's five entry words.
#define OFFER_WORDS 16u
#define CODE_BITS 23u
#define CODE_MOST 0x7FFFFFu

// The order of slots offered equally often (free.rs `rank`): pointers by
// back, ahead, width and the id before, the next-id read, the copy read,
// then ids. Ids and the id before lie below 4096. A back counted from the
// reply (REPLY_ANCHOR and more, at most eight of them) stands after the
// sixteen counted from the question, as its number does on the host.
// With `reads_first` (free.rs `Update::FreeReadsFirst`) the next-id read and
// the copy read stand before the pointers: codes 0 and 1, a pointer's code
// two more (a pointer's code is below 2^21 - 2: its back is at most 23).
__device__ static u32 entry_code(const u32* entry, u32 reads_first) {
    u32 kind = entry[0];
    if (kind == 2u) {
        u32 back = entry[1] < REPLY_ANCHOR ? entry[1] : POINTER_BACK + (entry[1] - REPLY_ANCHOR);
        u32 code = (back << 16) | (entry[2] << 13) | (entry[3] << 12) | entry[4];
        return reads_first ? code + 2u : code;
    }
    if (kind == 3u) {
        return reads_first ? 0u : 1u << 21;
    }
    if (kind == 4u) {
        return reads_first ? 1u : 2u << 21;
    }
    return (3u << 21) | entry[4];
}

// Larger for the slot that stands first: more counts, then the lower code.
// Two slots of one row never share it.
__device__ static u64 standing(u32 count, const u32* entry, u32 reads_first) {
    return ((u64)count << CODE_BITS) | (u64)(CODE_MOST - entry_code(entry, reads_first));
}

// A thread a job walks its reply as train_write does, reading the rows of the
// pass before (`old_*`) and writing none of them. mode 0 offers the target
// and each read that names it to every row of the place (`data`: one count an
// offer). mode 1 counts every kept slot of those rows right or wrong (`data`:
// the new rows).
extern "C" __global__ void free_walk(const u32* cfg, const u32* tok, const u32* jobs,
                                     const u32* order, const u32* keyed, u32* old_state, u32* old_keys,
                                     u32* old_slots, u32* state, u32* keys, u32* data, u32* flags,
                                     u32 old_capacity, u32 capacity, u32 count, u32 empty,
                                     u32 mode) {
    u32 mine = blockIdx.x * blockDim.x + threadIdx.x;
    if (mine >= count) {
        return;
    }
    const u32* job = jobs + (u64)order[mine] * JOB_WORDS;
    u32 start = job[0];
    u32 end = job[1];
    u32 held_count = job[2];
    const u32* held = job + 3;
    Rows old;
    old.state = old_state;
    old.keys = old_keys;
    old.slots = old_slots;
    old.capacity = old_capacity;
    Trunk trunk = trunk_of(cfg, keyed);
    Hist hist;
    hist_start(hist);
    u32 cursor = NONE;
    for (u32 position = start; position < end; ++position) {
        u32 target = tok[position];
        Place at;
        at.tok = tok;
        at.len = position;
        at.floor = window_floor(tok, position, cfg[CFG_CONTEXT], cfg[CFG_BOS]);
        at.start = start;
        at.cursor = cursor;
        at.stay = cfg[CFG_STAY];
        at.carry = cfg[CFG_CARRY];
        at.carry_held = cfg[CFG_CARRY_HELD];
        at.next_first = cfg[CFG_NEXT_FIRST];
        at.eos = cfg[CFG_EOS];
        at.words = trunk.words;
        at.stands = trunk.stands;
        u32 own;
        u32 shared;
        bool has_shared;
        tails(hist, at, trunk, &own, &shared, &has_shared);
        u32 history[8];
        hist_address(hist, trunk, history);
        u32 unused = 0u;
        Answer read = place_answer(old, held, held_count, history, own, shared, has_shared,
                                   empty, at, &unused);
        // The id, then the reads that name it: next, copy, the first pointers.
        u32 offers[3u + POINTERS_ADDED][5];
        u32 offered = 1u;
        offers[0][0] = 1u;
        offers[0][1] = 0u;
        offers[0][2] = 0u;
        offers[0][3] = 0u;
        offers[0][4] = target;
        for (u32 kind = 3u; kind <= 4u; ++kind) {
            u32 entry[5] = {kind, 0u, 0u, 0u, 0u};
            if (names(entry, at, target)) {
                for (u32 field = 0; field < 5u; ++field) {
                    offers[offered][field] = entry[field];
                }
                ++offered;
            }
        }
        Pointers pointers;
        pointers.reply = cfg[CFG_REPLY];
        pointers.reply_first = cfg[CFG_REPLY_FIRST];
        pointers_at(at, target, pointers);
        for (u32 index = 0; index < pointers.count; ++index) {
            for (u32 field = 0; field < 5u; ++field) {
                offers[offered][field] = pointers.entry[index][field];
            }
            ++offered;
        }
        u32 written = offered > 1u ? name(offers[1], at).source : NONE;
        u32 key[OFFER_WORDS];
        for (u32 index = 0; index < held_count; ++index) {
            for (u32 which = 0; which < (has_shared ? 2u : 1u); ++which) {
                row_key(held[index], empty, which ? shared : own, history, key);
                if (mode == 0u) {
                    for (u32 offer = 0; offer < offered; ++offer) {
                        for (u32 field = 0; field < 5u; ++field) {
                            key[KEY_WORDS + field] = offers[offer][field];
                        }
                        u32 slot = slot_of(state, keys, capacity, OFFER_WORDS, key, true);
                        if (slot == NONE) {
                            flags[FLAG_ROWS] = 1u;
                            return;
                        }
                        atomicAdd(data + slot, 1u);
                    }
                    continue;
                }
                u32 slot = slot_of(state, keys, capacity, KEY_WORDS, key, false);
                if (slot == NONE) {
                    continue;
                }
                u32* row = data + (u64)slot * ROW_WORDS;
                for (u32 kept = 0; kept < MAX_SLOTS; ++kept) {
                    u32* entry = row + kept * SLOT_WORDS;
                    if (entry[0] == 0u) {
                        continue;
                    }
                    Named named = name(entry, at);
                    if (named.ok) {
                        atomicAdd(entry + (named.token == target ? 5u : 6u), 1u);
                    }
                }
            }
        }
        cursor = read.found && read.named.token == target ? read.named.source : written;
        // The named choice, by the rows of the pass before (free.rs
        // `walk_free`).
        bool as_token = cfg[CFG_NAMED] && cursor != NONE &&
                        named_here(old, held, held_count, history, own, empty, at, target);
        hist_push(hist, target, cursor, trunk, as_token);
    }
}

// A thread an offer slot: the offer's row gets a slot in the new row table.
extern "C" __global__ void free_rows(const u32* offer_state, const u32* offer_keys,
                                     u32* row_state, u32* row_keys, u32* offer_row, u32* flags,
                                     u32 offer_capacity, u32 row_capacity) {
    u32 slot = blockIdx.x * blockDim.x + threadIdx.x;
    if (slot >= offer_capacity || offer_state[slot] != SLOT_READY) {
        return;
    }
    u32 key[KEY_WORDS];
    for (u32 word = 0; word < KEY_WORDS; ++word) {
        key[word] = offer_keys[(u64)slot * OFFER_WORDS + word];
    }
    u32 row = slot_of(row_state, row_keys, row_capacity, KEY_WORDS, key, true);
    if (row == NONE) {
        flags[FLAG_ROWS] = 1u;
    }
    offer_row[slot] = row;
}

// Round `round` of eight: among a row's offers that stand below the one the
// round before kept, the one that stands first. best: eight words a row.
extern "C" __global__ void free_best(const u32* offer_state, const u32* offer_keys,
                                     const u32* offer_counts, const u32* offer_row, u64* best,
                                     u32 offer_capacity, u32 round, u32 reads_first) {
    u32 slot = blockIdx.x * blockDim.x + threadIdx.x;
    if (slot >= offer_capacity || offer_state[slot] != SLOT_READY || offer_row[slot] == NONE) {
        return;
    }
    u64 mine = standing(offer_counts[slot], offer_keys + (u64)slot * OFFER_WORDS + KEY_WORDS,
                        reads_first);
    u64* row = best + (u64)offer_row[slot] * MAX_SLOTS;
    if (round > 0u && mine >= row[round - 1u]) {
        return;
    }
    atomicMax(row + round, mine);
}

// The offers the eight rounds kept become their row's slots, counts at zero.
extern "C" __global__ void free_keep(const u32* offer_state, const u32* offer_keys,
                                     const u32* offer_counts, const u32* offer_row,
                                     const u64* best, u32* row_slots, u32 offer_capacity,
                                     u32 reads_first) {
    u32 slot = blockIdx.x * blockDim.x + threadIdx.x;
    if (slot >= offer_capacity || offer_state[slot] != SLOT_READY || offer_row[slot] == NONE) {
        return;
    }
    const u32* entry = offer_keys + (u64)slot * OFFER_WORDS + KEY_WORDS;
    u64 mine = standing(offer_counts[slot], entry, reads_first);
    const u64* row = best + (u64)offer_row[slot] * MAX_SLOTS;
    for (u32 round = 0; round < MAX_SLOTS; ++round) {
        if (row[round] != mine) {
            continue;
        }
        u32* kept = row_slots + (u64)offer_row[slot] * ROW_WORDS + round * SLOT_WORDS;
        for (u32 field = 0; field < 5u; ++field) {
            kept[field] = entry[field];
        }
        kept[5] = 0u;
        kept[6] = 0u;
        return;
    }
}

// A thread a row: its counted slots in standing order, most often right
// first; a slot never right is dropped.
extern "C" __global__ void free_sort(const u32* row_state, u32* row_slots, u32 row_capacity,
                                     u32 reads_first) {
    u32 slot = blockIdx.x * blockDim.x + threadIdx.x;
    if (slot >= row_capacity || row_state[slot] != SLOT_READY) {
        return;
    }
    u32* row = row_slots + (u64)slot * ROW_WORDS;
    u32 sorted[ROW_WORDS];
    for (u32 word = 0; word < ROW_WORDS; ++word) {
        sorted[word] = 0u;
    }
    u32 live = 0u;
    for (u32 kept = 0; kept < MAX_SLOTS; ++kept) {
        const u32* entry = row + kept * SLOT_WORDS;
        if (entry[0] == 0u || entry[5] == 0u) {
            continue;
        }
        u64 mine = standing(entry[5], entry, reads_first);
        u32 at = live;
        while (at > 0u && standing(sorted[(at - 1u) * SLOT_WORDS + 5u],
                                   sorted + (at - 1u) * SLOT_WORDS, reads_first) < mine) {
            for (u32 field = 0; field < SLOT_WORDS; ++field) {
                sorted[at * SLOT_WORDS + field] = sorted[(at - 1u) * SLOT_WORDS + field];
            }
            --at;
        }
        for (u32 field = 0; field < SLOT_WORDS; ++field) {
            sorted[at * SLOT_WORDS + field] = entry[field];
        }
        ++live;
    }
    for (u32 word = 0; word < ROW_WORDS; ++word) {
        row[word] = sorted[word];
    }
}
