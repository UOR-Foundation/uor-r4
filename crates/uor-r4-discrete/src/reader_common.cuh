// Helpers shared by the reader kernels (reader_read.cu, reader_train.cu): the
// asked turn's forms, what a slot names at a place, slot ranking and one
// row's answer. Integer compares, shifts and table reads only.
#pragma once
typedef unsigned int u32;
typedef unsigned long long u64;

#define NONE 0xFFFFFFFFu
#define AT_START 0xFFFFFFFFu
#define AFTER_COPY 0xFFFFFFFEu
#define COPIED 4096u
#define FORM_WORDS 14u
#define KEY_WORDS 11u
#define SLOT_WORDS 7u
#define MAX_SLOTS 8u
#define ROW_WORDS 56u
#define STEP_WORDS 36u
#define MAX_LIMIT 128u
#define FORMS_HELD 6u
#define FORM_TOKENS 30u
#define FORM_GAP 12u
#define ROW_RIGHT 2u
// A pointer's `back` from here up anchors on the reply (conjunction.rs
// REPLY_ANCHOR).
#define REPLY_ANCHOR 128u
#define CLASS_FORM 0x80u
#define OPEN_FORM 0x40u
// Marks a form keyed a kept token at a time by the trunk (TRUNK_FORM of
// conjunction.rs): `codes` then holds a trunk code a token.
#define TRUNK_FORM 0x20u
#define OPEN_HEAD 16
#define OPEN_TAIL 8
#define OPEN_HEAD_LEAST 4

#define STATUS_READ 0u
#define STATUS_LADDER 1u
#define STATUS_NO_FORM 2u

struct Place {
    const u32* tok;
    u32 len;
    u32 floor;
    u32 start;
    u32 cursor;
    // A copy reads on from `cursor` where the last two ids stand there.
    u32 stay;
    // One code an id for the word a pointer is bound to (Stand::one under
    // KEY_WORD), or null: the word is the id itself.
    const u32* words = 0;
    // One code an id for the ids a pointer's stand compares (Stand::one
    // under KEY_STAND), or null: the stand compares the ids themselves.
    const u32* stands = 0;
    // A token read from a place is read from cursor + 1 where that place
    // holds it (Reads::carry).
    u32 carry = 0;
    // As carry, only where the row holds a next-token slot (Reads::carry_held).
    u32 carry_held = 0;
    // A pointer gives way to the row's next-token read where that names
    // another token (Reads::next_first, bit 0); bit 1, not where the pointer
    // names the end (Reads::next_keeps_end); bit 2, not where a trusted
    // token slot names the pointer's id (Reads::next_keeps_token).
    u32 next_first = 0;
    // The id that ends a reply.
    u32 eos = 0;
};

// Whether the row holds a next-token slot right at least `least` times.
__device__ static bool holds_next(const u32* row, u32 least) {
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        const u32* entry = row + slot * SLOT_WORDS;
        if (entry[0] == 3u && entry[5] >= least) {
            return true;
        }
    }
    return false;
}

struct Named {
    u32 ok;
    u32 token;
    u32 source;
};

struct Answer {
    u32 found;
    Named named;
    u32 index;
    u32 entry[5];
    u64 right;
    u64 spoke;
    u32 is_token;
};

// A 128-bit word as four u32, most significant first: shift in `bits` bits.
__device__ static void push_bits(u32* w, u32 bits, u32 value) {
    w[0] = (w[0] << bits) | (w[1] >> (32u - bits));
    w[1] = (w[1] << bits) | (w[2] >> (32u - bits));
    w[2] = (w[2] << bits) | (w[3] >> (32u - bits));
    w[3] = (w[3] << bits) | value;
}

__device__ static u32 find(const u32* table, u32 count, u32 width, const u32* key) {
    u32 low = 0;
    u32 high = count;
    while (low < high) {
        u32 middle = low + (high - low) / 2u;
        const u32* row = table + (u64)middle * width;
        int order = 0;
        for (u32 word = 0; word < width; ++word) {
            if (row[word] != key[word]) {
                order = row[word] < key[word] ? -1 : 1;
                break;
            }
        }
        if (order < 0) {
            low = middle + 1u;
        } else if (order > 0) {
            high = middle;
        } else {
            return middle;
        }
    }
    return NONE;
}

// The first place the reads may see for a target at `position` (window_at).
__device__ static u32 window_floor(const u32* tok, u32 position, u32 context, u32 bos) {
    u32 low = position > context ? position - context : 0u;
    u32 start = position;
    while (start > low) {
        --start;
        if (tok[start] == bos) {
            break;
        }
    }
    return start;
}

// The frames the trunk holds after one more id (TrunkKey::frame): each
// block's frame stepped by the id's step frame, six bits a block in `stepped`.
__device__ static void frame_step(u32* held, u32 stepped, const u32* compose) {
    for (u32 block = 0; block < 4u; ++block) {
        u32 step = (stepped >> (6u * block)) & 63u;
        held[block] = compose[step * 64u + held[block]];
    }
}

// Four held frames as one word, six bits a block.
__device__ static u32 frame_word(const u32* held) {
    return held[0] | (held[1] << 6u) | (held[2] << 12u) | (held[3] << 18u);
}

// The form that keeps turn[..head] and turn[resume..len] (Form::of, Form::open).
// With `compose`, `codes` holds the step frames of each id and the form is
// keyed by the one frame the trunk holds after the kept ids, under their
// count (Form::framed).
__device__ static void form_key(const u32* turn, u32 head, u32 resume, u32 len, const u32* codes,
                                u32 gap_at, u32 gap_len, u32* key, const u32* compose = 0) {
    for (u32 word = 0; word < 12u; ++word) {
        key[word] = (word % 4u == 3u) ? 1u : 0u;
    }
    if (compose) {
        u32 held[4] = {0u, 0u, 0u, 0u};
        u32 count = 0;
        for (u32 at = 0; at < len; ++at) {
            if (at >= head && at < resume) {
                continue;
            }
            frame_step(held, codes[turn[at]], compose);
            ++count;
        }
        key[2] = (1u << 8u) | (count >> 8u);
        key[3] = ((count & 0xFFu) << 24u) | frame_word(held);
        key[12] = gap_at;
        key[13] = gap_len;
        return;
    }
    u32 place = 0;
    for (u32 at = 0; at < len; ++at) {
        if (at >= head && at < resume) {
            continue;
        }
        u32 token = codes ? codes[turn[at]] : turn[at];
        push_bits(key + 4u * (place / 10u), 12u, token);
        ++place;
    }
    key[12] = gap_at;
    key[13] = gap_len;
}

// Kept forms of the turn, the whole turn first, then shorter gaps before longer.
__device__ static u32 held_forms(const u32* turn, u32 len, const u32* codes, u32 mark,
                                 const u32* forms, u32 form_count, u32* held,
                                 const u32* compose = 0) {
    u32 key[FORM_WORDS];
    u32 count = 0;
    form_key(turn, 0u, 0u, len, codes, 0u, mark, key, compose);
    u32 id = find(forms, form_count, FORM_WORDS, key);
    if (id != NONE) {
        held[count++] = id;
    }
    u32 longest = len < FORM_GAP ? len : FORM_GAP;
    for (u32 gap = 1; gap <= longest && count < FORMS_HELD; ++gap) {
        for (u32 at = 0; at + gap <= len && count < FORMS_HELD; ++at) {
            form_key(turn, at, at + gap, len, codes, at, gap | mark, key, compose);
            id = find(forms, form_count, FORM_WORDS, key);
            if (id != NONE) {
                held[count++] = id;
            }
        }
    }
    return count;
}

// Kept open forms of a long turn, those that keep most first, the longer
// opening on a tie (Form::each_open).
__device__ static u32 open_forms(const u32* turn, u32 len, const u32* codes, u32 mark,
                                 const u32* forms, u32 form_count, u32* held,
                                 const u32* compose = 0) {
    u32 key[FORM_WORDS];
    u32 count = 0;
    for (int kept = OPEN_HEAD + OPEN_TAIL; kept >= OPEN_HEAD_LEAST && count < FORMS_HELD; --kept) {
        for (int head = kept < OPEN_HEAD ? kept : OPEN_HEAD;
             head >= OPEN_HEAD_LEAST && count < FORMS_HELD; --head) {
            int tail = kept - head;
            if (tail > OPEN_TAIL) {
                break;
            }
            if ((u32)kept + FORM_GAP >= len) {
                continue;
            }
            form_key(turn, (u32)head, len - (u32)tail, len, codes, (u32)head,
                     OPEN_FORM | (u32)tail | mark, key, compose);
            u32 id = find(forms, form_count, FORM_WORDS, key);
            if (id != NONE) {
                held[count++] = id;
            }
        }
    }
    return count;
}

// What a slot names at a place (Entry::name, pointer_source under the pair stand).
__device__ static Named name(const u32* entry, const Place& at) {
    Named named;
    named.ok = 0;
    named.token = 0;
    named.source = NONE;
    const u32* tok = at.tok;
    u32 kind = entry[0];
    if (kind == 1u) {
        named.ok = 1;
        named.token = entry[4];
        return named;
    }
    u32 source = NONE;
    if (kind == 2u) {
        u32 back = entry[1];
        u32 ahead = entry[2];
        u32 wide = entry[3];
        u32 before = entry[4];
        u32 anchor;
        if (back >= REPLY_ANCHOR) {
            // Anchored on the reply's own id `back - REPLY_ANCHOR` places
            // before its end (anchor_place); never on the question.
            u32 behind = back - REPLY_ANCHOR;
            if (at.len < 1u + behind) {
                return named;
            }
            anchor = at.len - 1u - behind;
            if (anchor < at.start) {
                return named;
            }
        } else {
            if (at.start < 1u + back) {
                return named;
            }
            anchor = at.start - 1u - back;
        }
        u32 low = at.floor + wide;
        if (anchor < low) {
            return named;
        }
        if (ahead == 0u) {
            source = anchor;
        } else {
            const u32* stands = at.stands;
            u32 key = stands ? stands[tok[anchor]] : tok[anchor];
            u32 key_wide = wide ? (stands ? stands[tok[anchor - 1u]] : tok[anchor - 1u]) : 0u;
            u32 stand = NONE;
            for (u32 place = anchor; place > low;) {
                --place;
                if (place + ahead >= anchor) {
                    continue;
                }
                if (wide && (stands ? stands[tok[place - 1u]] : tok[place - 1u]) != key_wide) {
                    continue;
                }
                u32 word = tok[place + ahead - 1u];
                if (at.words) {
                    word = at.words[word];
                }
                if ((stands ? stands[tok[place]] : tok[place]) == key && word == before) {
                    stand = place;
                    break;
                }
            }
            if (stand == NONE) {
                return named;
            }
            source = stand + ahead;
            if (source >= anchor) {
                return named;
            }
        }
    } else if (kind == 3u) {
        if (at.cursor == NONE) {
            return named;
        }
        source = at.cursor + 1u;
        if (source >= at.start) {
            return named;
        }
    } else if (kind == 4u) {
        if (at.len == 0u) {
            return named;
        }
        u32 last = at.len - 1u;
        u32 stand = NONE;
        if (at.stay != 0u && at.cursor != NONE && at.cursor > at.floor && at.cursor < last &&
            tok[at.cursor - 1u] == tok[last - 1u] && tok[at.cursor] == tok[last]) {
            stand = at.cursor;
        }
        for (u32 place = last; stand == NONE && place > at.floor + 1u;) {
            --place;
            if (tok[place - 1u] == tok[last - 1u] && tok[place] == tok[last]) {
                stand = place;
                break;
            }
        }
        if (stand == NONE) {
            return named;
        }
        source = stand + 1u;
    } else {
        return named;
    }
    named.ok = 1;
    named.token = tok[source];
    named.source = source;
    return named;
}

// Slot a ranks before slot b: right more often of the times it spoke (one
// doubt added), a read before a token, then times right (HeldRow::ranked).
__device__ static bool ranks_before(const u32* row, u32 a, u32 b) {
    u64 right_a = row[a * SLOT_WORDS + 5u];
    u64 right_b = row[b * SLOT_WORDS + 5u];
    u64 spoke_a = right_a + row[a * SLOT_WORDS + 6u] + 1u;
    u64 spoke_b = right_b + row[b * SLOT_WORDS + 6u] + 1u;
    u64 left = right_b * spoke_a;
    u64 right = right_a * spoke_b;
    if (left != right) {
        return left < right;
    }
    u32 token_a = row[a * SLOT_WORDS] == 1u;
    u32 token_b = row[b * SLOT_WORDS] == 1u;
    if (token_a != token_b) {
        return token_a < token_b;
    }
    return right_b < right_a;
}

// Live slots in rank order, the lower slot on a tie.
__device__ static u32 rank(const u32* row, u32* order) {
    u32 count = 0;
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        if (row[slot * SLOT_WORDS + 5u] == 0u) {
            continue;
        }
        u32 at = count;
        while (at > 0u && ranks_before(row, slot, order[at - 1u])) {
            order[at] = order[at - 1u];
            --at;
        }
        order[at] = slot;
        ++count;
    }
    return count;
}

// One row's answer and whether its best slot is a read that names nothing
// (HeldRow::best over HeldRow::read, HeldRow::empty_read).
__device__ static Answer row_answer(const u32* row, const Place& at, u32* missed) {
    Answer answer;
    answer.found = 0;
    u32 order[MAX_SLOTS];
    u32 live = rank(row, order);
    u32 by = NONE;
    bool first = true;
    for (u32 turn = 0; turn < live; ++turn) {
        u32 slot = order[turn];
        const u32* entry = row + slot * SLOT_WORDS;
        if (entry[5] < ROW_RIGHT) {
            continue;
        }
        Named named = name(entry, at);
        if (first && (entry[0] == 2u || entry[0] == 4u) && !named.ok) {
            *missed = 1u;
        }
        first = false;
        if (named.ok) {
            answer.named = named;
            by = slot;
            break;
        }
    }
    if (by == NONE) {
        return answer;
    }
    // Under next_first a pointer gives way to the row's next-token read where
    // that names another token, and under bit 1 not where the pointer names
    // the end, under bit 2 not where a trusted token slot names the pointer's
    // id (HeldRow::read).
    bool keeps = (at.next_first & 2u) != 0u && answer.named.token == at.eos;
    if ((at.next_first & 4u) != 0u) {
        for (u32 slot = 0; slot < MAX_SLOTS && !keeps; ++slot) {
            const u32* entry = row + slot * SLOT_WORDS;
            if (entry[0] != 1u || entry[5] < ROW_RIGHT) {
                continue;
            }
            Named token = name(entry, at);
            keeps = token.ok && token.token == answer.named.token;
        }
    }
    if ((at.next_first & 1u) != 0u && !keeps && row[by * SLOT_WORDS] == 2u) {
        for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
            const u32* entry = row + slot * SLOT_WORDS;
            if (entry[0] != 3u || entry[5] < ROW_RIGHT) {
                continue;
            }
            Named next = name(entry, at);
            if (next.ok && next.token != answer.named.token) {
                answer.named = next;
                by = slot;
            }
            break;
        }
    }
    // The place is the one the first ranked copying slot read this token from.
    u32 source = NONE;
    for (u32 turn = 0; turn < live; ++turn) {
        const u32* entry = row + order[turn] * SLOT_WORDS;
        if (entry[5] < ROW_RIGHT) {
            continue;
        }
        Named named = name(entry, at);
        if (named.ok && named.token == answer.named.token && named.source != NONE) {
            source = named.source;
            break;
        }
    }
    // Under carry the next-token read's place goes first where it names the
    // same token, under carry_held only where the row holds a next-token
    // slot (HeldRow::source_of).
    bool carry = at.carry != 0u || (at.carry_held != 0u && holds_next(row, ROW_RIGHT));
    if (carry && source != NONE && at.cursor != NONE && at.cursor + 1u < at.start &&
        at.tok[at.cursor + 1u] == answer.named.token) {
        source = at.cursor + 1u;
    }
    answer.named.source = source;
    const u32* named_by = row + by * SLOT_WORDS;
    for (u32 field = 0; field < 5u; ++field) {
        answer.entry[field] = named_by[field];
    }
    // The record is that of the first slot holding the same entry.
    u32 record = by;
    for (u32 slot = 0; slot < MAX_SLOTS; ++slot) {
        const u32* entry = row + slot * SLOT_WORDS;
        if (entry[5] == 0u) {
            continue;
        }
        bool same = true;
        for (u32 field = 0; field < 5u; ++field) {
            same = same && entry[field] == named_by[field];
        }
        if (same) {
            record = slot;
            break;
        }
    }
    answer.right = row[record * SLOT_WORDS + 5u];
    answer.spoke = answer.right + row[record * SLOT_WORDS + 6u] + 1u;
    answer.is_token = named_by[0] == 1u;
    answer.found = 1;
    return answer;
}
