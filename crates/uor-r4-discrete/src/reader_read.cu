// The saved question reader's read, one thread a prompt: the asked turn's
// kept forms, then a greedy reply read from held rows found by binary search
// in the flat tables of conjunction/flat.rs. Integer compares, shifts and
// table reads only. Each step writes the 36 raw words the host replay
// compares (conjunction.rs step_words with the form's own fourteen words).
//
// Laid out for the read choices of the saved M2 readers alone: the pair
// stand, slots ranked precise, a place answered across its forms. A place no
// held row answers is read from the ladder's pair row and the copy read
// (Ladder::next) when the ladder has no suffix order above the pair, and so
// is every place of a prompt with no kept form (Ladder::reply; the status
// stays STATUS_NO_FORM and the read is marked). With a suffix order above
// the pair the thread stops at either and marks its status.
#include "reader_common.cuh"

#define PAIR_READ_WORDS 3u
// In the fourth meta word: a prompt with no kept form, read from the ladder.
#define NO_FORM_READ 4u

// The ladder's next id after tok[floor..len] (Ladder::next with no suffix
// order, Flat::ladder_next): the pair row's output, against the copy read
// where the two differ and the row trusts the copy more; the copy read alone
// where the pair has no row; NONE where neither names an id.
// `pairs`: one code an id the pair is addressed and compared by, or none.
__device__ static u32 ladder_next(const u32* tok, u32 floor, u32 len, const u32* pair_keys,
                                  const u32* pair_reads, u32 pair_count, const u32* pairs) {
    u32 size = len - floor;
    u32 copy = NONE;
    if (size >= 3u) {
        // The latest earlier place the last two ids stood together (copy_at).
        u32 last = len - 1u;
        u32 near = pairs ? pairs[tok[last]] : tok[last];
        u32 far = pairs ? pairs[tok[last - 1u]] : tok[last - 1u];
        for (u32 place = last - 1u; place > floor; --place) {
            if ((pairs ? pairs[tok[place - 1u]] : tok[place - 1u]) == far &&
                (pairs ? pairs[tok[place]] : tok[place]) == near) {
                copy = tok[place + 1u];
                break;
            }
        }
    }
    if (size >= 2u) {
        u32 key = pairs ? 4096u * pairs[tok[len - 2u]] + pairs[tok[len - 1u]]
                        : 4096u * tok[len - 2u] + tok[len - 1u];
        u32 found = find(pair_keys, pair_count, 1u, &key);
        if (found != NONE) {
            const u32* row = pair_reads + (u64)found * PAIR_READ_WORDS;
            if (copy != NONE && copy != row[0] && row[1] > row[2]) {
                return copy;
            }
            return row[0];
        }
    }
    return copy;
}

// The best-standing answer of the held forms' rows of one key; the earlier,
// more specific form keeps a tie (Asked::answer, `first` under across).
__device__ static Answer rows_answer(const u32* row_keys, const u32* row_slots, u32 row_count,
                                     const u32* held, u32 held_count, const u32* history,
                                     u32 tail, u32 empty, const Place& at, u32* missed) {
    Answer best;
    best.found = 0;
    u32 key[KEY_WORDS];
    key[1] = empty;
    key[2] = tail;
    for (u32 word = 0; word < 8u; ++word) {
        key[3u + word] = history[word];
    }
    for (u32 index = 0; index < held_count; ++index) {
        key[0] = held[index];
        u32 found = find(row_keys, row_count, KEY_WORDS, key);
        if (found == NONE) {
            continue;
        }
        Answer answer = row_answer(row_slots + (u64)found * ROW_WORDS, at, missed);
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

// Whether `token`, read from a place here, stands in the reply so far as its
// own id (Asked::named_here): counted over every row the place reads under
// its own tail, the rows kept for an empty read first in a pass that reads
// them, a token slot for it was right at least as often as the rows' reads
// that name it here (HeldRow::said).
__device__ static bool named_here(const u32* row_keys, const u32* row_slots, u32 row_count,
                                  const u32* held, u32 held_count, const u32* history, u32 tail,
                                  u32 pass, const Place& at, u32 token) {
    u64 said = 0;
    u64 read = 0;
    u32 key[KEY_WORDS];
    key[2] = tail;
    for (u32 word = 0; word < 8u; ++word) {
        key[3u + word] = history[word];
    }
    for (u32 rows = pass ? 1u : 0u;; --rows) {
        key[1] = rows;
        for (u32 index = 0; index < held_count; ++index) {
            key[0] = held[index];
            u32 found = find(row_keys, row_count, KEY_WORDS, key);
            if (found == NONE) {
                continue;
            }
            const u32* row = row_slots + (u64)found * ROW_WORDS;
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
        if (rows == 0u) {
            break;
        }
    }
    return said > 0u && said >= read;
}

// params: vocabulary, context, bos, eos, forms, rows, codes, limit, stride, prompts,
// whether the forms are keyed by the trunk code of each kept token, the pair
// rows, whether the ladder is the pair row and the copy read alone, and
// whether a copy slot stays on the place the id before was read from; then,
// for a reader keyed by a trunk beyond a code a kept id: whether the forms are
// keyed by one frame, whether the reply so far is, and where in `keyed` stand
// the step frames of each id, the composition table, and one code an id for
// an id of the reply so far, for the tail, for a pointer's word and for the
// ids a pointer's stand compares, and for the two ids a pair row is addressed
// by (NONE: that key holds the id itself); whether an id read from a
// place stands in the reply so far as its own id where the rows say it more
// often than they read it (Reads::named); and last whether an id read from a
// place is read from the place after the last copied one where that place
// holds it (Reads::carry), and whether only where the row holds a next-token
// slot (Reads::carry_held); and whether a pointer gives way to the row's
// next-token read where that names another token (Reads::next_first, bit 0),
// not where the pointer names the end under bit 1 (Reads::next_keeps_end),
// nor where a trusted token slot names its id under bit 2
// (Reads::next_keeps_token).
// work: one row of `stride` ids a prompt, the prompt first; the reply is
// written after it. out_meta: reply ids, status, read again from the rows for
// an empty read, and two bits: a read came up empty (1), and a held row
// answers the reply's first place in the first pass, which reads no row kept
// for an empty read (2); and a prompt with no kept form was read from the
// ladder alone (4).
extern "C" __global__ void reader_read(const u32* params, const u32* forms, const u32* row_keys,
                                       const u32* row_slots, const u32* codes,
                                       const u32* pair_keys, const u32* pair_reads,
                                       const u32* keyed, u32* work, const u32* prompt_len,
                                       u32* out_words, u32* out_meta) {
    u32 prompt = blockIdx.x * blockDim.x + threadIdx.x;
    if (prompt >= params[9]) {
        return;
    }
    u32 context = params[1];
    u32 bos = params[2];
    u32 eos = params[3];
    u32 form_count = params[4];
    u32 row_count = params[5];
    u32 code_count = params[6];
    u32 limit = params[7];
    u32 stride = params[8];
    u32* tok = work + (u64)prompt * stride;
    u32 start = prompt_len[prompt];
    u32* words = out_words + (u64)prompt * limit * STEP_WORDS;
    u32* meta = out_meta + (u64)prompt * 4u;
    meta[0] = 0u;
    meta[1] = STATUS_NO_FORM;
    meta[2] = 0u;
    meta[3] = 0u;
    if (limit > MAX_LIMIT || start + limit > stride) {
        return;
    }

    // The asked turn: the ids after the latest EOS, at most thirty.
    u32 turn_floor = window_floor(tok, start, context, bos);
    u32 low = start > FORM_TOKENS ? start - FORM_TOKENS : 0u;
    if (low < turn_floor) {
        low = turn_floor;
    }
    u32 first = low;
    for (u32 place = start; place > low;) {
        --place;
        if (tok[place] == eos) {
            first = place + 1u;
            break;
        }
    }
    u32 turn_len = start - first;
    u32 held[FORMS_HELD];
    // Keyed by the trunk, every form is over the trunk codes and none over
    // token ids or class codes.
    // Keyed by one frame, a form is the frame the trunk holds after its kept
    // ids, stepped here from the step frames and the composition table.
    bool frame = params[14] != 0u;
    bool framed_history = params[15] != 0u;
    const u32* steps = params[16] != NONE ? keyed + params[16] : 0;
    const u32* compose = params[17] != NONE ? keyed + params[17] : 0;
    const u32* history_codes = params[18] != NONE ? keyed + params[18] : 0;
    const u32* tail_codes = params[19] != NONE ? keyed + params[19] : 0;
    const u32* word_codes = params[20] != NONE ? keyed + params[20] : 0;
    const u32* stand_codes = params[21] != NONE ? keyed + params[21] : 0;
    const u32* pair_codes = params[22] != NONE ? keyed + params[22] : 0;
    u32 vocabulary = params[0];
    if ((frame || framed_history) && (!steps || !compose)) {
        return;
    }
    bool trunk = params[10] != 0u || frame;
    const u32* form_codes = frame ? steps : (trunk ? codes : 0);
    const u32* form_compose = frame ? compose : 0;
    u32 form_mark = trunk ? TRUNK_FORM : 0u;
    u32 held_count = held_forms(tok + first, turn_len, form_codes, form_mark, forms, form_count,
                                held, form_compose);
    if (held_count == 0u && code_count > 0u && !trunk) {
        bool coded = true;
        for (u32 place = first; place < start; ++place) {
            coded = coded && tok[place] < code_count;
        }
        if (coded) {
            held_count =
                held_forms(tok + first, turn_len, codes, CLASS_FORM, forms, form_count, held);
        }
    }
    if (held_count == 0u) {
        u32 long_first = turn_floor;
        for (u32 place = start; place > turn_floor;) {
            --place;
            if (tok[place] == eos) {
                long_first = place + 1u;
                break;
            }
        }
        if (long_first < start && tok[long_first] == bos) {
            ++long_first;
        }
        if (start - long_first > (u32)OPEN_HEAD_LEAST + FORM_GAP) {
            held_count = open_forms(tok + long_first, start - long_first, form_codes, form_mark,
                                    forms, form_count, held, form_compose);
        }
    }
    if (held_count == 0u) {
        // No kept form meets the asked turn: the reply is the ladder's alone
        // (Ladder::reply), each step the words of no_form_words. Read only
        // where the ladder is the pair row and the copy read.
        if (params[12] == 0u) {
            return;
        }
        u32 len = start;
        while (len - start < limit) {
            u32 floor = window_floor(tok, len, context, bos);
            u32 token =
                ladder_next(tok, floor, len, pair_keys, pair_reads, params[11], pair_codes);
            if (token == NONE) {
                break;
            }
            u32* step = words + (u64)(len - start) * STEP_WORDS;
            step[0] = 3u;
            for (u32 word = 1u; word < STEP_WORDS - 1u; ++word) {
                step[word] = NONE;
            }
            step[STEP_WORDS - 1u] = token;
            tok[len++] = token;
            if (token == eos) {
                break;
            }
        }
        meta[0] = len - start;
        meta[3] = NO_FORM_READ;
        return;
    }

    u32 symbols[MAX_LIMIT];
    u32 first_row = 0;
    for (u32 pass = 0; pass < 2u; ++pass) {
        u32 missed = 0;
        u32 len = start;
        u32 cursor = NONE;
        u32 symbol_count = 0;
        u32 copied_from = NONE;
        while (len - start < limit) {
            Place at;
            at.tok = tok;
            at.len = len;
            at.floor = window_floor(tok, len, context, bos);
            at.start = start;
            at.cursor = cursor;
            at.stay = params[13];
            at.carry = params[24];
            at.carry_held = params[25];
            at.next_first = params[26];
            at.eos = eos;
            at.words = word_codes;
            at.stands = stand_codes;
            bool has_ahead = cursor != NONE && cursor + 1u < start;
            u32 ahead = has_ahead ? tok[cursor + 1u] : NONE;
            bool copying = symbol_count > 0u && symbols[symbol_count - 1u] == COPIED;
            u32 own = AT_START;
            u32 shared = 0u;
            bool has_shared = false;
            if (copying && has_ahead) {
                // The tail as the reader's stand codes the id ahead.
                own = tail_codes ? tail_codes[ahead < vocabulary ? ahead : 0u] : ahead;
                shared = AFTER_COPY;
                has_shared = true;
            } else if (copying) {
                own = AFTER_COPY;
            }
            u32 history[8];
            for (u32 word = 0; word < 8u; ++word) {
                history[word] = (word % 4u == 3u) ? 1u : 0u;
            }
            u32 from = symbol_count > 16u ? symbol_count - 16u : 0u;
            if (framed_history) {
                // The frame the trunk holds after the reply's ids that were
                // not copied, under the count of symbols and a mark of which
                // of the last sixteen were copied runs (History::address).
                u32 frames[4] = {0u, 0u, 0u, 0u};
                for (u32 place = 0; place < symbol_count; ++place) {
                    u32 symbol = symbols[place];
                    if (symbol != COPIED) {
                        frame_step(frames, steps[symbol < vocabulary ? symbol : 0u], compose);
                    }
                }
                u32 copied = 0u;
                for (u32 place = from; place < symbol_count; ++place) {
                    copied = (copied << 1u) | (symbols[place] == COPIED ? 1u : 0u);
                }
                history[1] = 1u;
                history[2] = (symbol_count << 8u) | (copied >> 8u);
                history[3] = ((copied & 0xFFu) << 24u) | frame_word(frames);
            } else {
                // The last sixteen symbols, thirteen bits each under a
                // leading one, an id as the reader's stand codes it.
                for (u32 place = from; place < symbol_count; ++place) {
                    u32 symbol = symbols[place];
                    if (history_codes && symbol != COPIED) {
                        symbol = history_codes[symbol < vocabulary ? symbol : 0u];
                    }
                    push_bits(history + 4u * ((place - from) / 8u), 13u, symbol);
                }
            }

            Answer answer;
            answer.found = 0;
            u32 hit_own = 0;
            u32 hit_tail = 0;
            u32 hit_empty = 0;
            for (u32 rows = pass ? 1u : 0u;; --rows) {
                answer = rows_answer(row_keys, row_slots, row_count, held, held_count, history,
                                     own, rows, at, &missed);
                hit_own = 1u;
                hit_tail = own;
                hit_empty = rows;
                if (!answer.found && has_shared) {
                    answer = rows_answer(row_keys, row_slots, row_count, held, held_count,
                                         history, shared, rows, at, &missed);
                    hit_own = 0u;
                    hit_tail = shared;
                }
                if (answer.found || rows == 0u) {
                    break;
                }
            }
            if (pass == 0u && len == start && answer.found) {
                first_row = 2u;
            }
            u32* step = words + (u64)(len - start) * STEP_WORDS;
            if (!answer.found) {
                if (params[12] == 0u) {
                    meta[0] = len - start;
                    meta[1] = STATUS_LADDER;
                    meta[2] = pass;
                    meta[3] = missed | first_row;
                    return;
                }
                u32 token =
                    ladder_next(tok, at.floor, len, pair_keys, pair_reads, params[11], pair_codes);
                if (token == NONE) {
                    break;
                }
                // The words of a ladder step (step_words with no held row).
                step[0] = 2u;
                for (u32 word = 1u; word < 16u; ++word) {
                    step[word] = NONE;
                }
                step[16] = pass;
                step[17] = 0u;
                step[18] = NONE;
                for (u32 word = 0; word < 8u; ++word) {
                    step[19u + word] = history[word];
                }
                step[27] = cursor;
                step[28] = ahead;
                for (u32 field = 0; field < 5u; ++field) {
                    step[29u + field] = 0u;
                }
                step[34] = NONE;
                step[35] = token;
                cursor = NONE;
                copied_from = NONE;
                symbols[symbol_count++] = token;
                tok[len++] = token;
                if (token == eos) {
                    break;
                }
                continue;
            }

            const u32* form = forms + (u64)held[answer.index] * FORM_WORDS;
            step[0] = hit_own ? 0u : 1u;
            step[1] = answer.index;
            for (u32 word = 0; word < FORM_WORDS; ++word) {
                step[2u + word] = form[word];
            }
            step[16] = pass;
            step[17] = hit_empty;
            step[18] = hit_tail;
            for (u32 word = 0; word < 8u; ++word) {
                step[19u + word] = history[word];
            }
            step[27] = cursor;
            step[28] = ahead;
            for (u32 field = 0; field < 5u; ++field) {
                step[29u + field] = answer.entry[field];
            }
            step[34] = answer.named.source;
            step[35] = answer.named.token;

            // A run of copied ids is one symbol while each is read from the
            // place after the last.
            // Under the named choice an id the rows say stands as itself,
            // unless it carries a copied run on (History::push).
            cursor = answer.named.source;
            if (cursor == NONE) {
                symbols[symbol_count++] = answer.named.token;
            } else {
                bool follows = copied_from != NONE && copied_from + 1u == cursor;
                bool run = copying && follows;
                bool as_token = !run && params[23] != 0u &&
                                named_here(row_keys, row_slots, row_count, held, held_count,
                                           history, own, pass, at, answer.named.token);
                if (as_token) {
                    symbols[symbol_count++] = answer.named.token;
                } else if (!run) {
                    symbols[symbol_count++] = COPIED;
                }
            }
            copied_from = cursor;
            tok[len++] = answer.named.token;
            if (answer.named.token == eos) {
                break;
            }
        }
        meta[0] = len - start;
        meta[1] = STATUS_READ;
        meta[2] = pass;
        meta[3] = missed | first_row;
        if (!missed) {
            break;
        }
    }
}
