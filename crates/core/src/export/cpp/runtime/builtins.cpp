// ---- Built-in functions ----

[[noreturn]] void wrong_type(int at, const Str& name, const Str& wanted, const V& found, const Str& example) {
    wrong(at, name + "(...) memerlukan " + wanted + ", bukan " + type_name(found), "Contoh: " + example + ".");
}
Items& need_list(const char* name, const V& v, const Str& example, int at) {
    if (v.kind != LIST) wrong(at, Str(name) + "(...) memerlukan list, bukan " + type_name(v), "Contoh: " + example + ", dengan d sebuah list.");
    return items_of(v);
}
const Str& need_text(const char* name, const V& v, const Str& example, int at) {
    if (v.kind != TEXT) wrong_type(at, name, "teks", v, example);
    return text_of(v).s;
}
double need_real(const char* name, const V& v, int at) {
    if (!is_number(v)) wrong_type(at, name, "angka", v, Str(name) + "(2.5)");
    return real(v);
}
[[noreturn]] void outside(const char* name, const V& v, const char* wanted, int at) {
    wrong(at, Str(name) + "(...) tidak ada untuk angka " + show(v), Str("Angkanya harus ") + wanted + ".");
}
[[noreturn]] void not_comparable(const char* name, int at) {
    wrong(at, Str(name) + "(...) menemukan nilai yang tidak bisa dibandingkan", "Isinya harus angka semua, teks semua, atau list yang isinya sejenis.");
}
std::vector<V> every(const char* name, const V& v, int at) {
    if (v.kind == LIST) return items_of(v).all();
    if (v.kind == TEXT) return characters(text_of(v).s);
    if (v.kind != MAP && v.kind != SET && v.kind != MULTISET && v.kind != HEAP) wrong_type(at, name, "list, teks, map, atau lugut", v, Str(name) + "([3, 1, 2])");
    return snapshot(v, false);
}

V run_text(V* a, int count, int at) {
    if (count == 1) return a[0].kind == TEXT ? a[0] : text(show(a[0]));
    if (a[1].kind != INT || a[1].i < 0 || a[1].i > 20) wrong(at, "banyaknya angka di belakang koma harus 0 sampai 20", "Contoh: tulisan(3.14159, 2).");
    if (!is_number(a[0])) wrong_type(at, "tulisan", "angka", a[0], "tulisan(3.14159, 2)");
    if (a[0].kind == INT) return text(show(a[0]) + (a[1].i ? "." + Str(a[1].i, '0') : ""));
    char buffer[400];
    snprintf(buffer, sizeof buffer, "%.*f", int(a[1].i), a[0].d);
    Str s = buffer;
    if (s.find_first_not_of("-0.") == Str::npos && s[0] == '-') s.erase(0, 1);
    return text(s);
}
V to_number(const V& v, int at) {
    if (is_number(v)) return v;
    if (v.kind == BIG) return V(whole_of_big(v, at));
    const Str &whole = need_text("angko", v, "angko(\"12\")", at), s = trimmed(whole);
    auto digits = [](const Str& s) { return !s.empty() && s.find_first_not_of("0123456789") == Str::npos; };
    Str body = s[0] == '-' ? s.substr(1) : s;
    size_t point = body.find('.');
    Str fraction = point == Str::npos ? "0" : body.substr(point + 1);
    body = body.substr(0, point);
    if (!digits(body) || !digits(fraction))
        fail(at, INPUT, "inda bisa manjadi angko: \"" + whole + "\"", "\"" + whole + "\" tidak bisa diubah ke angka", "Tulis angka saja, misalnya 12 atau 3.5.");
    if (fraction.find_first_not_of('0') != Str::npos) return finite(strtod(s.c_str(), nullptr), at);
    Int n = 0, sign = s[0] == '-' ? -1 : 1;
    for (char c : body)
        if (__builtin_mul_overflow(n, 10, &n) || __builtin_add_overflow(n, sign * (c - '0'), &n)) too_large(at);
    return V(n);
}
V run_number(V* a, int, int at) {
    if (a[0].kind != LIST) return to_number(a[0], at);
    std::vector<V> out = items_of(a[0]).all();
    for (V& x : out) x = to_number(x, at);
    return list(std::move(out));
}
V run_random(V* a, int, int at) {
    static uint64_t state = getenv("MANDAILANG_SEED") ? strtoull(getenv("MANDAILANG_SEED"), nullptr, 10)
                                                      : std::random_device()() ^ uint64_t(std::chrono::steady_clock::now().time_since_epoch().count());
    if (a[0].kind != INT || a[1].kind != INT) wrong(at, "parbaeni(...) memerlukan dua bilangan bulat", "Contoh: parbaeni(1, 6).");
    if (a[0].i > a[1].i)
        wrong(at, "batas bawah acak (" + show(a[0]) + ") lebih besar dari batas atasnya (" + show(a[1]) + ")",
              "Tukar urutannya: parbaeni(" + show(a[1]) + ", " + show(a[0]) + ").");
    uint64_t z = state += 0x9e3779b97f4a7c15;
    z = (z ^ z >> 30) * 0xbf58476d1ce4e5b9;
    z = (z ^ z >> 27) * 0x94d049bb133111eb;
    z ^= z >> 31;
    unsigned __int128 span = __int128(a[1].i) - a[0].i + 1;
    return V(Int(a[0].i + __int128(z * span >> 64)));
}
Int size_of(const V& v) {
    switch (v.kind) {
        case TEXT: return text_of(v).length;
        case LIST: return items_of(v).size();
        case MAP: return map_of(v).size();
        case SET: return set_of(v).size();
        case MULTISET: return multiset_of(v).size;
        case HEAP: return heap_of(v).size();
        default: return -1;
    }
}
Int count_in(const V& target, const V& item, int at) {
    Int count = 0;
    if (target.kind == MULTISET) {
        auto found = multiset_of(target).counts.find(item);
        return found == multiset_of(target).counts.end() ? 0 : found->second;
    }
    if (target.kind == TEXT) {
        const Str &s = text_of(target).s, &part = need_text("bahat", item, "bahat(\"horas\", \"a\")", at);
        if (part.empty()) wrong(at, "teks yang dihitung tidak boleh kosong", "Untuk banyaknya huruf, tulis bahat(t).");
        for (size_t found = 0; (found = s.find(part, found)) != Str::npos; found += part.size()) count++;
        return count;
    }
    if (target.kind != LIST) wrong_type(at, "bahat", "list, teks, atau multiset", target, "bahat([4, 7, 4], 4)");
    for (size_t i = 0; i < items_of(target).size(); i++) count += equal(items_of(target)[i], item, 0, at);
    return count;
}
V run_length(V* a, int count, int at) {
    if (count == 2) return V(count_in(a[0], a[1], at));
    Int size = size_of(a[0]);
    if (size < 0) wrong(at, Str("bahat(...) memerlukan teks atau list, bukan ") + type_name(a[0]), "Contoh: bahat(\"horas\") atau bahat([1, 2, 3]).");
    return V(size);
}
void put(Multiset& m, V item) {
    m.counts[std::move(item)]++;
    m.size++;
}
V run_push(V* a, int count, int at) {
    if (size_of(a[0]) >= MAX_SIZE) long_list(at);
    if (count == 3) {
        Items& items = need_list("tamba", a[0], "tamba(d, 0, 4)", at);
        Str size = std::to_string(items.size());
        if (a[1].kind != INT) wrong_type(at, "tamba", "posisi berupa angka", a[1], "tamba(d, 0, 4)");
        if (a[1].i < 0 || a[1].i > Int(items.size()))
            fail(at, INDEX, "inda adong isi i indeks " + show(a[1]), "list berisi " + size + " nilai, jadi potongan " + show(a[1]) + " tidak ada",
                 "Potongan yang terpanjang adalah [0.." + size + "], tanpa batas akhirnya.");
        items.insert(a[1].i, a[2]);
    } else if (a[0].kind == SET) {
        set_of(a[0]).insert(key(a[1], at));
    } else if (a[0].kind == MULTISET) {
        put(multiset_of(a[0]), key(a[1], at));
    } else if (a[0].kind == HEAP) {
        heap_of(a[0]).push_back(key(a[1], at));
        std::push_heap(heap_of(a[0]).begin(), heap_of(a[0]).end(), Greater());
    } else if (a[0].kind == MAP) {
        wrong(at, "map diisi lewat kuncinya, bukan dengan tamba(...)", "Contoh: m[\"kunci\"] = nilai.");
    } else {
        need_list("tamba", a[0], "tamba(d, 4)", at).push(std::move(a[1]));
    }
    return NOTHING;
}
V run_take(V* a, int count, int at) {
    if (a[0].kind == MAP && count == 2) {
        auto found = map_of(a[0]).find(a[1]);
        if (found == map_of(a[0]).end()) missing_key(at, show(a[1]));
        V v = found->second;
        map_of(a[0]).erase(found);
        return v;
    }
    if (a[0].kind == HEAP && count == 1) {
        std::vector<V>& items = heap_of(a[0]);
        if (items.empty()) empty_list(at, "buat");
        std::pop_heap(items.begin(), items.end(), Greater());
        V v = std::move(items.back());
        items.pop_back();
        return v;
    }
    Items& items = need_list("buat", a[0], "buat(d) untuk isi terakhir, buat(d, 0) untuk isi pertama", at);
    if (!items.size()) empty_list(at, "buat");
    return items.remove(count == 1 ? items.size() - 1 : position(a[1], "list", items.size(), at));
}
V run_remove(V* a, int, int at) {
    if (a[0].kind == MAP) return V(map_of(a[0]).erase(a[1]) > 0);
    if (a[0].kind == SET) return V(set_of(a[0]).erase(a[1]) > 0);
    if (a[0].kind == MULTISET) {
        Multiset& m = multiset_of(a[0]);
        auto found = m.counts.find(a[1]);
        if (found == m.counts.end()) return V(false);
        if (--found->second == 0) m.counts.erase(found);
        m.size--;
        return V(true);
    }
    if (a[0].kind == LIST) wrong(at, "apus(...) hanya untuk map, lugut, dan multiset", "Untuk menghapus isi list di indeks i, pakai buat(d, i).");
    wrong_type(at, "apus", "map, lugut, atau multiset", a[0], "apus(m, \"kunci\")");
}
Int find_in(const char* name, const V& target, const V& item, int at) {
    if (target.kind == TEXT) {
        const Str& part = need_text(name, item, Str(name) + "(\"horas\", \"ra\")", at);
        size_t found = text_of(target).s.find(part);
        if (found == Str::npos) return -1;
        return std::count_if(text_of(target).s.begin(), text_of(target).s.begin() + found, starts_character);
    }
    if (target.kind != LIST) wrong_type(at, name, "list atau teks", target, Str(name) + "([4, 7], 7)");
    for (size_t i = 0; i < items_of(target).size(); i++)
        if (equal(items_of(target)[i], item, 0, at)) return i;
    return -1;
}
V run_has(V* a, int, int at) {
    if (a[0].kind == MAP) return V(map_of(a[0]).count(a[1]) > 0);
    if (a[0].kind == SET) return V(set_of(a[0]).count(a[1]) > 0);
    if (a[0].kind == MULTISET) return V(count_in(a[0], a[1], at) > 0);
    return V(find_in("adong", a[0], a[1], at) >= 0);
}
V run_find(V* a, int, int at) { return V(find_in("jalaki", a[0], a[1], at)); }
V run_get_or(V* a, int, int at) {
    if (a[0].kind == MAP) {
        auto found = map_of(a[0]).find(a[1]);
        return found == map_of(a[0]).end() ? a[2] : found->second;
    }
    if ((a[0].kind == LIST || a[0].kind == TEXT) && a[1].kind == INT && (a[1].i < 0 || a[1].i >= size_of(a[0]))) return a[2];
    return item(Two{a[0], a[1]}, at);
}
V run_sort(V* a, int count, int at) {
    if (count == 1) {
        std::vector<V> items = need_list("susun", a[0], "susun(d)", at).all();
        if (std::all_of(items.begin(), items.end(), [](const V& v) { return v.kind == INT; })) {
            std::sort(items.begin(), items.end(), [](const V& a, const V& b) { return a.i < b.i; });
        } else {
            bool mixed = false;
            std::stable_sort(items.begin(), items.end(), [&](const V& a, const V& b) { return order(a, b, 0, mixed) < 0; });
            if (mixed) not_comparable("susun", at);
        }
        items_of(a[0]) = Items(std::move(items));
        return NOTHING;
    }
    Frame frame("susun", at);
    std::vector<V> items = need_list("susun", a[0], "susun(d, urutan)", at).all();
    std::vector<std::pair<V, V>> pairs;
    for (V& x : items) pairs.emplace_back(need(call(a[1], Args<1>{{x}}, 1, at), "f", false, at), x);
    bool mixed = false;
    std::stable_sort(pairs.begin(), pairs.end(), [&](auto& a, auto& b) { return order(a.first, b.first, 0, mixed) < 0; });
    if (mixed) not_comparable("susun", at);
    for (size_t i = 0; i < pairs.size(); i++) items[i] = pairs[i].second;
    items_of(a[0]) = Items(std::move(items));
    return NOTHING;
}
// The values of `f(3, 5)` or `f([3, 5])`, and at least one.
std::vector<V> arguments(const char* name, V* a, int count, const Str& example, int at) {
    if (count == 1) {
        std::vector<V> all = need_list(name, a[0], example, at).all();
        if (all.empty()) empty_list(at, name);
        return all;
    }
    return std::vector<V>(a, a + count);
}
V extreme(const char* name, V* a, int count, int sign, int at) {
    if (count == 1 && (a[0].kind == SET || a[0].kind == MULTISET || a[0].kind == MAP || a[0].kind == HEAP)) {
        std::vector<V> ends;
        if (a[0].kind == SET && size_of(a[0])) ends = {*set_of(a[0]).begin(), *set_of(a[0]).rbegin()};
        if (a[0].kind == MULTISET && size_of(a[0])) ends = {multiset_of(a[0]).counts.begin()->first, multiset_of(a[0]).counts.rbegin()->first};
        if (a[0].kind == MAP && size_of(a[0])) ends = {map_of(a[0]).begin()->first, map_of(a[0]).rbegin()->first};
        if (a[0].kind == HEAP && size_of(a[0])) ends = {heap_of(a[0])[0], sign < 0 ? V() : *std::max_element(heap_of(a[0]).begin(), heap_of(a[0]).end(), Less())};
        if (ends.empty()) empty_list(at, name);
        return reveal(ends[sign > 0]);
    }
    std::vector<V> all = arguments(name, a, count, Str(name) + "(d) atau " + name + "(3, 5)", at);
    bool mixed = false;
    size_t best = 0;
    for (size_t i = 1; i < all.size(); i++)
        if (order(all[i], all[best], 0, mixed) * sign > 0) best = i;
    if (mixed) not_comparable(name, at);
    return all[best];
}
V run_smallest(V* a, int count, int at) { return extreme("menek", a, count, -1, at); }
V run_largest(V* a, int count, int at) { return extreme("godang", a, count, 1, at); }
template <class C, class Get> V nearest(C& items, const V& value, bool below, Get get) {
    auto found = below ? items.upper_bound(value) : items.lower_bound(value);
    if (found == (below ? items.begin() : items.end())) return EMPTY;
    return reveal(get(below ? *--found : *found));
}
V neighbour(const char* name, V* a, bool below, int at) {
    if (a[0].kind == SET) return nearest(set_of(a[0]), a[1], below, [](const V& v) { return v; });
    if (a[0].kind == MULTISET) return nearest(multiset_of(a[0]).counts, a[1], below, [](auto& entry) { return entry.first; });
    if (a[0].kind == MAP) return nearest(map_of(a[0]), a[1], below, [](auto& entry) { return entry.first; });
    if (a[0].kind != LIST)
        wrong(at, Str(name) + "(...) memerlukan lugut, map, atau list yang urut, bukan " + type_name(a[0]), Str("Contoh: ") + name + "(lugut([1, 5, 9]), 6).");
    size_t low = 0, high = items_of(a[0]).size();
    bool mixed = false;
    while (low < high) {
        size_t middle = (low + high) / 2;
        int found = order(items_of(a[0])[middle], a[1], 0, mixed);
        if (found < 0 || (below && found == 0)) low = middle + 1;
        else high = middle;
    }
    if (mixed) not_comparable(name, at);
    return V(Int(low) - below);
}
V run_below(V* a, int, int at) { return neighbour("itoru", a, true, at); }
V run_above(V* a, int, int at) { return neighbour("iginjang", a, false, at); }
V run_sum(V* a, int, int at) {
    V total(0);
    for (const V& x : every("etong", a[0], at)) {
        if (!is_any_number(x)) wrong_type(at, "etong", "list berisi angka", x, "etong([1, 2, 3])");
        update<Add>(total, x, at);
    }
    return total;
}
V run_split(V* a, int count, int at) {
    const Str example = "sarak(\"3 5\") atau sarak(\"3,5\", \",\")", &s = need_text("sarak", a[0], example, at);
    std::vector<V> out;
    if (count == 2) {
        const Str& separator = need_text("sarak", a[1], example, at);
        if (separator.empty()) return list(characters(s));
        size_t from = 0;
        for (size_t to; (to = s.find(separator, from)) != Str::npos; from = to + separator.size()) out.push_back(text(s.substr(from, to - from)));
        out.push_back(text(s.substr(from)));
        return list(std::move(out));
    }
    size_t from = 0;
    for (size_t at = 0; at < s.size();) {
        size_t start = at;
        if (!is_space(next_character(s, at))) continue;
        if (start > from) out.push_back(text(s.substr(from, start - from)));
        from = at;
    }
    if (from < s.size()) out.push_back(text(s.substr(from)));
    return list(std::move(out));
}
V run_join(V* a, int count, int at) {
    Str separator = count == 2 ? need_text("padomu", a[1], "padomu(d, \" \")", at) : "", out;
    bool first = true;
    for (const V& x : every("padomu", a[0], at)) {
        if (!first) out += separator;
        first = false;
        out += show(x);
        if (Int(out.size()) > MAX_SIZE) long_text(at);
    }
    return text(out);
}
V run_replace(V* a, int count, int at) {
    if (count == 2) {
        Frame frame("gonti", at);
        std::vector<V> items = every("gonti", a[0], at);
        for (V& x : items) x = need(call(a[1], Args<1>{{x}}, 1, at), "f", false, at);
        return list(std::move(items));
    }
    const Str example = "gonti(\"a-b\", \"-\", \" \")";
    const Str &s = need_text("gonti", a[0], example, at), &old = need_text("gonti", a[1], example, at), &with = need_text("gonti", a[2], example, at);
    if (old.empty()) wrong(at, "teks yang diganti tidak boleh kosong", "Contoh: " + example + ".");
    Str out;
    size_t from = 0;
    for (size_t to; (to = s.find(old, from)) != Str::npos; from = to + old.size()) {
        out.append(s, from, to - from) += with;
        if (Int(out.size()) > MAX_SIZE) long_text(at);
    }
    out.append(s, from, Str::npos);
    if (Int(out.size()) > MAX_SIZE) long_text(at);
    return text(out);
}
V run_filter(V* a, int, int at) {
    Frame frame("pili", at);
    std::vector<V> out;
    for (V& x : every("pili", a[0], at))
        if (truth(need(call(a[1], Args<1>{{x}}, 1, at), "f", false, at), at)) out.push_back(x);
    return list(std::move(out));
}
V run_kind(V* a, int, int) { return text(type_name(a[0])); }
V run_refuse(V* a, int, int at) { fail(at, REFUSED, show(a[0]), "program ini sendiri yang berhenti dengan tolak(...)", "Baca pesannya, atau tangani dengan cubo."); }
V run_now(V*, int, int at) {
    using namespace std::chrono;
    return finite(duration<double>(system_clock::now().time_since_epoch()).count(), at);
}
V run_list(V* a, int count, int at) { return list(count ? every("list", a[0], at) : std::vector<V>()); }
V run_map(V* a, int count, int at) {
    if (!count) return map_from({});
    if (a[0].kind == MAP) return map_from(map_of(a[0]));
    const Str example = "map([[\"a\", 1], [\"b\", 2]])";
    std::map<V, V, Less> out;
    Items& pairs = need_list("map", a[0], example, at);
    for (size_t i = 0; i < pairs.size(); i++) {
        if (pairs[i].kind != LIST || items_of(pairs[i]).size() != 2) wrong_type(at, "map", "list berisi pasangan", pairs[i], example);
        // It is copied unless this is the last reference, and the pair holds one.
        V k = items_of(pairs[i])[0];
        out[key(k, at)] = items_of(pairs[i])[1];
    }
    return map_from(std::move(out));
}
V run_set(V* a, int count, int at) {
    if (!count) return set_from({});
    std::vector<V> items = every("lugut", a[0], at);
    return set_with(items.data(), items.size(), at);
}
V run_multiset(V* a, int count, int at) {
    V m(MULTISET, new Multiset);
    if (count)
        for (V& x : every("multiset", a[0], at)) put(multiset_of(m), key(x, at));
    return m;
}
V run_heap(V* a, int count, int at) {
    std::vector<V> items;
    if (count) items = every("heap", a[0], at);
    for (V& x : items) x = key(x, at);
    return heap_from(std::move(items));
}
V run_copy(V* a, int, int at) { return copy(a[0], at); }
V run_reverse(V* a, int, int at) {
    std::vector<V> items = every("balik", a[0], at);
    std::reverse(items.begin(), items.end());
    return a[0].kind == TEXT ? concat(items.data(), items.size(), at) : list(std::move(items));
}
V run_upper(V* a, int, int at) { return text(with_case(need_text("upper", a[0], "upper(t)", at), true)); }
V run_lower(V* a, int, int at) { return text(with_case(need_text("lower", a[0], "lower(t)", at), false)); }
V run_trim(V* a, int, int at) { return text(trimmed(need_text("trim", a[0], "trim(t)", at))); }
V run_ord(V* a, int, int at) {
    const Str& s = need_text("ord", a[0], "ord(\"a\")", at);
    size_t start = 0;
    if (text_of(a[0]).length != 1) wrong(at, "ord(...) memerlukan tepat satu huruf, bukan " + std::to_string(text_of(a[0]).length), "Contoh: ord(\"a\") atau ord(t[0]).");
    return V(int(next_character(s, start)));
}
V run_chr(V* a, int, int at) {
    if (a[0].kind != INT) wrong_type(at, "chr", "angka", a[0], "chr(97)");
    if (a[0].i < 0 || a[0].i > 0x10FFFF || (a[0].i >= 0xD800 && a[0].i < 0xE000)) wrong(at, "tidak ada huruf dengan nomor " + show(a[0]), "Contoh: chr(97) adalah \"a\".");
    return character(a[0].i);
}
V run_abs(V* a, int, int at) {
    if (a[0].kind == INT) return a[0].i < 0 ? negate(a[0], at) : a[0];
    if (a[0].kind == BIG) return big_of(a[0]).negative ? negate(a[0], at) : a[0];
    return finite(std::fabs(need_real("abs", a[0], at)), at);
}
V run_sqrt(V* a, int, int at) {
    double n = need_real("sqrt", a[0], at);
    if (n < 0) outside("sqrt", a[0], "0 atau lebih", at);
    return finite(std::sqrt(n), at);
}
V run_round(V* a, int, int at) { return a[0].kind == INT || a[0].kind == BIG ? a[0] : finite(std::round(need_real("hibul", a[0], at)), at); }
V run_floor(V* a, int, int at) { return a[0].kind == INT || a[0].kind == BIG ? a[0] : finite(std::floor(need_real("floor", a[0], at)), at); }
V run_ceil(V* a, int, int at) { return a[0].kind == INT || a[0].kind == BIG ? a[0] : finite(std::ceil(need_real("ceil", a[0], at)), at); }
V run_sin(V* a, int, int at) { return finite(std::sin(need_real("sin", a[0], at)), at); }
V run_cos(V* a, int, int at) { return finite(std::cos(need_real("cos", a[0], at)), at); }
V run_tan(V* a, int, int at) { return finite(std::tan(need_real("tan", a[0], at)), at); }
V arc(const char* name, double (*angle)(double), const V& v, int at) {
    double n = need_real(name, v, at);
    if (std::fabs(n) > 1) outside(name, v, "-1 sampai 1", at);
    return finite(angle(n), at);
}
V run_asin(V* a, int, int at) { return arc("asin", std::asin, a[0], at); }
V run_acos(V* a, int, int at) { return arc("acos", std::acos, a[0], at); }
V run_atan2(V* a, int, int at) {
    double y = need_real("atan2", a[0], at);
    return finite(std::atan2(y, need_real("atan2", a[1], at)), at);
}
V run_log(V* a, int, int at) {
    double n = need_real("log", a[0], at);
    if (n <= 0) outside("log", a[0], "lebih dari 0", at);
    return finite(std::log(n), at);
}
V run_exp(V* a, int, int at) { return finite(std::exp(need_real("exp", a[0], at)), at); }

