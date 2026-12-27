// ---- Copies and keys ----

V copy_within(const V& v, int depth, Int& room, int at) {
    if (room-- <= 0) long_list(at);
    auto inner = [&](const V& item) {
        if (depth >= MAX_DEPTH) too_deep(at);
        return copy_within(item, depth + 1, room, at);
    };
    std::vector<V> out;
    switch (v.kind) {
        case LIST:
            for (size_t i = 0; i < items_of(v).size(); i++) out.push_back(inner(items_of(v)[i]));
            return list(std::move(out));
        case RECORD:
            for (const V& field : record_of(v).fields) out.push_back(inner(field));
            return record(*record_of(v).shape, std::move(out));
        case MAP: {
            std::map<V, V, Less> entries;
            for (auto& entry : map_of(v)) entries.emplace_hint(entries.end(), entry.first, inner(entry.second));
            return map_from(std::move(entries));
        }
        case SET: return set_from(set_of(v));
        case MULTISET: {
            Multiset* m = new Multiset(multiset_of(v));
            m->owners = 1;
            return V(MULTISET, m);
        }
        case HEAP: return heap_from(heap_of(v));
        default: return v;
    }
}
V copy(const V& v, int at) {
    Int room = MAX_SIZE;
    return copy_within(v, 0, room, at);
}
void check_key(const V& v, int depth, int at) {
    if (v.kind == LIST || v.kind == RECORD) {
        if (depth >= MAX_DEPTH) too_deep(at);
        if (v.kind == LIST)
            for (size_t i = 0; i < items_of(v).size(); i++) check_key(items_of(v)[i], depth + 1, at);
        else
            for (const V& field : record_of(v).fields) check_key(field, depth + 1, at);
    } else if (v.kind > TEXT) {
        wrong(at, Str(type_name(v)) + " tidak bisa menjadi kunci atau isi lugut dan heap",
              "Pakai angka, teks, atau list yang berisi angka dan teks.");
    }
}
// Whether nobody else refers to it, all the way down.
bool is_private(const V& v) {
    if (v.kind != LIST && v.kind != RECORD) return true;
    if (v.o->owners > 1) return false;
    if (v.kind == LIST) {
        for (size_t i = 0; i < items_of(v).size(); i++)
            if (!is_private(items_of(v)[i])) return false;
        return true;
    }
    return std::all_of(record_of(v).fields.begin(), record_of(v).fields.end(), is_private);
}
// A key must never change, so a list that the program can still reach is copied.
V key(const V& v, int at) {
    if (v.kind <= TEXT) return v;
    check_key(v, 0, at);
    return is_private(v) ? v : copy(v, at);
}
V reveal(const V& key) { return key.kind == LIST || key.kind == RECORD ? copy(key, 0) : key; }

