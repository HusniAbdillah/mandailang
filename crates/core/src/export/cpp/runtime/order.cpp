// ---- Comparing ----

int order(const V& a, const V& b, int depth, bool& mixed) {
    if (is_any_number(a) && is_any_number(b)) return compare_numbers(a, b);
    if (a.kind == b.kind) {
        if (a.kind == TEXT) return compare(text_of(a).s.compare(text_of(b).s), 0);
        if (a.kind == BOOL || a.kind == EMPTY) return compare(a.i, b.i);
        if (a.kind == LIST && depth < MAX_DEPTH) {
            if (a.o == b.o) return 0;
            const Items &x = items_of(a), &y = items_of(b);
            for (size_t i = 0; i < x.size() && i < y.size(); i++)
                if (int found = order(x[i], y[i], depth + 1, mixed)) return found;
            return compare(x.size(), y.size());
        }
        if (a.kind == RECORD && depth < MAX_DEPTH && record_of(a).shape == record_of(b).shape) {
            for (size_t i = 0; a.o != b.o && i < record_of(a).fields.size(); i++)
                if (int found = order(record_of(a).fields[i], record_of(b).fields[i], depth + 1, mixed)) return found;
            return 0;
        }
    }
    mixed = true;
    return compare(strcmp(type_name(a), type_name(b)), 0);
}
bool same_key(const V& a, const V& b) { return !Less()(a, b) && !Less()(b, a); }

bool equal(const V& a, const V& b, int depth, int at) {
    if (is_any_number(a) && is_any_number(b)) return compare_numbers(a, b) == 0;
    if (a.kind != b.kind) return false;
    if (a.kind < TEXT) return a.i == b.i;
    if (a.kind == TEXT) return text_of(a).s == text_of(b).s;
    if (a.o == b.o) return true;
    auto deeper = [&] {
        if (depth >= MAX_DEPTH) limit(at, "nilai yang dibandingkan bertingkat terlalu dalam", "Bandingkan isinya satu per satu.");
    };
    switch (a.kind) {
        case LIST: {
            const Items &x = items_of(a), &y = items_of(b);
            deeper();
            if (x.size() != y.size()) return false;
            for (size_t i = 0; i < x.size(); i++)
                if (!equal(x[i], y[i], depth + 1, at)) return false;
            return true;
        }
        case RECORD:
            if (record_of(a).shape != record_of(b).shape) return false;
            deeper();
            for (size_t i = 0; i < record_of(a).fields.size(); i++)
                if (!equal(record_of(a).fields[i], record_of(b).fields[i], depth + 1, at)) return false;
            return true;
        case MAP: {
            auto &x = map_of(a), &y = map_of(b);
            if (x.size() != y.size()) return false;
            if (!std::equal(x.begin(), x.end(), y.begin(), [](auto& p, auto& q) { return same_key(p.first, q.first); })) return false;
            deeper();
            for (auto p = x.begin(), q = y.begin(); p != x.end(); ++p, ++q)
                if (!equal(p->second, q->second, depth + 1, at)) return false;
            return true;
        }
        case SET: return set_of(a).size() == set_of(b).size() && std::equal(set_of(a).begin(), set_of(a).end(), set_of(b).begin(), same_key);
        case MULTISET: {
            auto &x = multiset_of(a).counts, &y = multiset_of(b).counts;
            return x.size() == y.size() && std::equal(x.begin(), x.end(), y.begin(), [](auto& p, auto& q) { return p.second == q.second && same_key(p.first, q.first); });
        }
        case FUNCTION: {
            const Function &f = function_of(a), &g = function_of(b);
            return f.taken.empty() && g.taken.empty() && f.code == g.code && f.builtin == g.builtin && f.shape == g.shape;
        }
        default: return false;
    }
}

