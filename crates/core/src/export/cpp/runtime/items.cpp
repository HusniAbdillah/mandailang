// ---- Items ----

[[noreturn]] void not_a_sequence(const V& v, int at) {
    wrong(at, Str("tanda [ ] hanya untuk list, teks, dan map, bukan ") + type_name(v), "Buat list dengan kurung siku, misalnya baen d = [1, 2, 3].");
}
const char* unit(const Str& kind) { return kind == "teks" ? "huruf" : "nilai"; }
[[noreturn, gnu::noinline]] void bad_position(const V& index, const Str& kind, Int size, int at) {
    Str hint = "Tulis misalnya d[0] untuk isi pertama.";
    if (index.kind == FLOAT) wrong(at, "indeks " + kind + " harus bilangan bulat, bukan " + show(index), hint);
    if (index.kind != INT) wrong(at, "indeks " + kind + " harus angka, bukan " + type_name(index), hint);
    if (size) hint = "Indeks mulai dari 0, jadi yang tersedia 0 sampai " + std::to_string(size - 1) + ".";
    else if (kind == "list") hint = "Listnya masih kosong; isi dulu dengan tamba(list, nilai).";
    else hint = "Teksnya kosong; periksa dulu dengan bahat(...).";
    fail(at, INDEX, "inda adong isi i indeks " + show(index),
         kind + " berisi " + std::to_string(size) + " " + unit(kind) + ", tidak ada indeks " + show(index), hint);
}
inline size_t position(const V& index, const char* kind, Int size, int at) {
    if (index.kind != INT || index.i < 0 || index.i >= size) bad_position(index, kind, size, at);
    return index.i;
}
[[gnu::noinline]] V other_item(const V& target, const V& index, int at) {
    if (target.kind == TEXT) {
        const Text& t = text_of(target);
        size_t start = offset(t, position(index, "teks", t.length, at));
        return character(next_character(t.s, start));
    }
    if (target.kind != MAP) not_a_sequence(target, at);
    auto found = map_of(target).find(index);
    if (found == map_of(target).end()) missing_key(at, show(index));
    return found->second;
}
inline V item(Two t, int at) {
    if (t.a.kind == LIST) {
        Items& items = items_of(t.a);
        return items[position(t.b, "list", items.size(), at)];
    }
    return other_item(t.a, t.b, at);
}
[[noreturn]] void not_changeable(const V& v, int at) {
    if (v.kind == TEXT) wrong(at, "huruf di dalam teks tidak bisa diubah", "Pecah dulu menjadi list dengan sarak(t, \"\"), lalu gabungkan dengan padomu(d).");
    not_a_sequence(v, at);
}
inline void set_item(Three t, int at) {
    if (t.a.kind == LIST) {
        Items& items = items_of(t.a);
        items[position(t.b, "list", items.size(), at)] = std::move(t.c);
        return;
    }
    if (t.a.kind != MAP) not_changeable(t.a, at);
    V k = key(t.b, at);
    if (Int(map_of(t.a).size()) >= MAX_SIZE) long_list(at);
    map_of(t.a)[k] = std::move(t.c);
}
template <Op op> inline void update_item(Three t, int at) {
    if (t.a.kind == LIST) {
        Items& items = items_of(t.a);
        V& target = items[position(t.b, "list", items.size(), at)];
        if (target.kind == INT && t.c.kind == INT && whole(op, target.i, t.c.i, target.i)) return;
        target = slow(op, target, t.c, at);
        return;
    }
    if (t.a.kind != MAP) not_changeable(t.a, at);
    set_item(Three{t.a, t.b, slow(op, item(Two{t.a, t.b}, at), t.c, at)}, at);
}
Int bound(const V& v, int at) {
    if (v.kind != INT)
        wrong(at, "batas rentang harus bilangan bulat, bukan " + (v.kind == FLOAT ? show(v) : Str(type_name(v))), "Contoh rentang: 0..9 atau 1..=9.");
    return v.i;
}
// Without an end the slice runs to the last item.
V slice(Three t, const char* dots, int at) {
    if (t.a.kind != LIST && t.a.kind != TEXT) not_a_sequence(t.a, at);
    bool open = t.c.kind == UNSET;
    Int size = t.a.kind == LIST ? Int(items_of(t.a).size()) : text_of(t.a).length;
    Int first = bound(t.b, at), past = open ? size : bound(t.c, at);
    if (dots[2] && past < INT64_MAX) past++;
    if (first < 0 || first > past || past > size) {
        Str kind = type_name(t.a), range = show(t.b) + dots + show(t.c), length = std::to_string(size);
        fail(at, INDEX, "inda adong isi i indeks " + range, kind + " berisi " + length + " " + unit(kind) + ", jadi potongan " + range + " tidak ada",
             !open && first > past ? Str("Batas awalnya harus lebih kecil dari batas akhirnya.")
                                   : "Potongan yang terpanjang adalah [0.." + length + "]; batas akhirnya tidak ikut.");
    }
    if (t.a.kind == LIST) return list(items_of(t.a).copy(first, past));
    size_t from = offset(text_of(t.a), first);
    return text(text_of(t.a).s.substr(from, offset(text_of(t.a), past) - from));
}

[[noreturn]] void not_a_record(const V& v, const Str& name, int at) {
    wrong(at, "tanda titik di ." + name + " hanya untuk bontuk dan map, bukan " + type_name(v), "Untuk memanggil fungsi, tambahkan kurung: ." + name + "().");
}
// Field names are shared, so comparing addresses is enough.
V& field_of(const V& record, const V& name, int at) {
    const Shape& shape = *record_of(record).shape;
    for (size_t i = 0; i < shape.fields.size(); i++)
        if (shape.fields[i].o == name.o) return record_of(record).fields[i];
    Str known;
    for (const V& field : shape.fields) known += (known.empty() ? "" : ", ") + text_of(field).s;
    undefined(text_of(name).s.c_str(), (Str("Isi ") + shape.name + " adalah " + known + ".").c_str(), at);
}
V field(const V& target, const V& name, int at) {
    if (target.kind == RECORD) return field_of(target, name, at);
    if (target.kind != MAP) not_a_record(target, text_of(name).s, at);
    return other_item(target, name, at);
}
void set_field(Three t, int at) {
    if (t.a.kind == RECORD) field_of(t.a, t.b, at) = std::move(t.c);
    else if (t.a.kind == MAP) map_of(t.a)[t.b] = std::move(t.c);
    else not_a_record(t.a, text_of(t.b).s, at);
}
template <Op op> void update_field(Three t, int at) {
    set_field(Three{t.a, t.b, slow(op, field(t.a, t.b, at), t.c, at)}, at);
}

// Everything in a collection that cannot be walked by position.
std::vector<V> snapshot(const V& v, bool pairs) {
    std::vector<V> out;
    if (v.kind == MAP)
        for (auto& entry : map_of(v)) out.push_back(pairs ? list({reveal(entry.first), entry.second}) : reveal(entry.first));
    if (v.kind == SET)
        for (const V& x : set_of(v)) out.push_back(reveal(x));
    if (v.kind == MULTISET)
        for (auto& entry : multiset_of(v).counts)
            for (Int i = 0; i < entry.second; i++) out.push_back(reveal(entry.first));
    if (v.kind == HEAP) {
        for (const V& x : heap_of(v)) out.push_back(reveal(x));
        std::sort(out.begin(), out.end(), Less());
    }
    return out;
}
// `satiop x : items`. Items added to a list on the way are visited too.
struct Walk {
    V source, item;
    size_t at = 0;
    Walk(V v, bool pairs, int line) : source(std::move(v)) {
        if (source.kind == MAP || source.kind == SET || source.kind == MULTISET || source.kind == HEAP) source = list(snapshot(source, pairs));
        else if (source.kind != LIST && source.kind != TEXT)
            wrong(line, Str("satiop memerlukan list, teks, map, lugut, atau rentang, bukan ") + type_name(source),
                  "Untuk menghitung dari 0 sampai sebelum n, tulis satiop i : 0..n.");
    }
    bool next() {
        if (source.kind == TEXT) {
            if (at >= text_of(source).s.size()) return false;
            item = character(next_character(text_of(source).s, at));
            return true;
        }
        if (at >= items_of(source).size()) return false;
        item = items_of(source)[at++];
        return true;
    }
};
// `satiop i : start..end`
struct Range {
    Int at, left;
    Range(Two t, bool inclusive, int line) : at(bound(t.a, line)) {
        __int128 count = __int128(bound(t.b, line)) - at + inclusive;
        left = count < 0 ? 0 : count > INT64_MAX ? INT64_MAX : Int(count);
    }
    void step() {
        left--;
        at = Int(uint64_t(at) + 1);
    }
};
std::vector<V> unpack(const V& v, Int names, int at) {
    if (v.kind != LIST) wrong(at, std::to_string(names) + " nama memerlukan list, bukan " + type_name(v), "Contoh: baen a, b = angko(sarak(sapai)).");
    if (Int(items_of(v).size()) != names)
        fail(at, ARITY, "inda sarupo etongan ni isi na",
             "ada " + std::to_string(names) + " nama, tetapi listnya berisi " + std::to_string(items_of(v).size()) + " nilai",
             "Samakan banyaknya nama dengan banyaknya isi list.");
    return items_of(v).all();
}

