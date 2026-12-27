// ---- Operators ----

// Operands in braces are computed from left to right.
struct Two {
    const V &a, &b;
};
struct Three {
    const V &a, &b;
    V c;
};
template <int N> struct Args {
    V v[N];
    operator V*() { return v; }
};

enum Op { Add, Sub, Mul, Div, FloorDiv, Rem, Pow, Eq, Ne, Lt, Le, Gt, Ge, BitAnd, BitOr, BitXor, ShiftLeft, ShiftRight };
const char* const SYMBOLS[] = {"+", "-", "*", "/", "//", "%", "**", "==", "!=", "<", "<=", ">", ">=", "&", "|", "^", "<<", ">>"};

inline bool is_comparison(Op op) { return op >= Eq && op <= Ge; }
inline bool accepts(Op op, int order) {
    switch (op) {
        case Eq: return order == 0;
        case Ne: return order != 0;
        case Lt: return order < 0;
        case Le: return order <= 0;
        case Gt: return order > 0;
        default: return order >= 0;
    }
}
// Leaves `out` alone if the result is not a whole number that fits.
inline bool whole(Op op, Int x, Int y, Int& out) {
    Int r;
    switch (op) {
        case Add:
            if (__builtin_add_overflow(x, y, &r)) return false;
            break;
        case Sub:
            if (__builtin_sub_overflow(x, y, &r)) return false;
            break;
        case Mul:
            if (__builtin_mul_overflow(x, y, &r)) return false;
            break;
        case Div:
            if (y == 0 || (y == -1 && x == INT64_MIN) || x % y != 0) return false;
            r = x / y;
            break;
        case FloorDiv:
            if (y == 0 || (y == -1 && x == INT64_MIN)) return false;
            r = x / y;
            break;
        case Rem:
            if (y == 0) return false;
            if (((x | y) >> 32) == 0) r = uint32_t(x) % uint32_t(y);
            else r = y == -1 ? 0 : x % y;
            break;
        case BitAnd: r = x & y; break;
        case BitOr: r = x | y; break;
        case BitXor: r = x ^ y; break;
        case ShiftLeft:
            if (y < 0 || y > 63) return false;
            r = Int(uint64_t(x) << y);
            if (r >> y != x) return false;
            break;
        case ShiftRight:
            if (y < 0 || y > 63) return false;
            r = x >> y;
            break;
        default: return false;
    }
    out = r;
    return true;
}
bool power(Int base, Int exponent, Int& r) {
    r = 1;
    if (base == 0 || base == 1) return r = exponent ? base : 1, true;
    if (base == -1) return r = exponent % 2 ? -1 : 1, true;
    while (exponent-- > 0)
        if (__builtin_mul_overflow(r, base, &r)) return false;
    return true;
}
// False if there is no result.
bool arithmetic(Op op, const V& a, const V& b, V& out) {
    if (is_comparison(op)) return out = V(accepts(op, compare_numbers(a, b))), true;
    if (a.kind == INT && b.kind == INT) {
        Int r;
        if (op == Pow && b.i >= 0) return power(a.i, b.i, r) && (out = V(r), true);
        if (whole(op, a.i, b.i, r)) return out = V(r), true;
        if (op == Pow) return number(std::pow(double(a.i), double(b.i)), out);
        if (op == Div && b.i != 0 && a.i % (b.i == -1 ? 1 : b.i) != 0) return number(double(a.i) / double(b.i), out);
        return false;
    }
    double x = real(a), y = real(b);
    switch (op) {
        case Add: return number(x + y, out);
        case Sub: return number(x - y, out);
        case Mul: return number(x * y, out);
        case Div: return number(x / y, out);
        case FloorDiv: return number(std::round((x - std::fmod(x, y)) / y), out);
        case Rem: return number(std::fmod(x, y), out);
        case Pow: return number(y == 0.5 ? std::sqrt(x) : std::pow(x, y), out);
        default: return false;
    }
}
[[noreturn]] void mismatch(Op op, const V& a, const V& b, int at) {
    bool has_text = a.kind == TEXT || b.kind == TEXT;
    Str hint = "Kedua sisinya harus angka.";
    if (op == Add && has_text) hint = "Ubah dulu ke teks dengan tulisan(...), misalnya \"umur \" + tulisan(12).";
    else if (op == Add && a.kind == LIST) hint = "Untuk menambah isi list, pakai tamba(list, nilai).";
    else if (op == Add) hint = "Tanda + hanya untuk angka dengan angka, atau teks dengan teks.";
    else if (op == Mul && !has_text) hint = "Kedua sisinya harus angka. Untuk mengulang isi list, tulis [0] * 5.";
    else if (is_comparison(op)) hint = "Bandingkan dua nilai yang jenisnya sama.";
    else if (op >= BitAnd) hint = "Untuk syarat \"dan\" dan \"atau\", pakai dohot dan sanga.";
    if (has_text && op != Add) hint += " Ubah teks ke angka dengan angko(...).";
    wrong(at, Str("tanda ") + SYMBOLS[op] + " tidak bisa dipakai untuk " + type_name(a) + " dan " + type_name(b), hint);
}
[[noreturn]] void failure(Op op, const V& a, const V& b, int at) {
    if (!is_number(a) || !is_number(b)) mismatch(op, a, b, at);
    bool both = a.kind == INT && b.kind == INT;
    if (op >= BitAnd) {
        if (!both) wrong(at, Str("tanda ") + SYMBOLS[op] + " hanya untuk bilangan bulat", "Bulatkan dulu dengan hibul(...), atau pakai // 1.");
        if (b.i < 0 || b.i > 63) wrong(at, "bit tidak bisa digeser sejauh " + show(b), "Geser sejauh 0 sampai 63.");
        too_large(at);
    }
    bool divides = op == Div || op == FloorDiv || op == Rem;
    auto zero = [](const V& v) { return v.kind == INT && v.i == 0; };
    if ((divides && zero(b)) || (op == Pow && zero(a) && real(b) < 0))
        divide_by_zero(at);
    if (op == Pow && real(a) < 0 && b.kind == FLOAT)
        wrong(at, "angka negatif tidak bisa dipangkatkan dengan pecahan " + show(b), "Pastikan angkanya 0 atau lebih sebelum mencari akarnya.");
    too_large(at);
}
void append(V& target, const V& more, int at) {
    Text& t = text_of(target);
    if (Int(t.s.size() + text_of(more).s.size()) > MAX_SIZE) long_text(at);
    t.length += text_of(more).length;
    t.s += text_of(more).s;
}
void extend(V& target, const V& more, int at) {
    size_t count = items_of(more).size();
    if (Int(items_of(target).size() + count) > MAX_SIZE) long_list(at);
    for (size_t i = 0; i < count; i++) items_of(target).push(V(items_of(more)[i]));
}
V repeat(const V& v, Int times, int at) {
    if (times < 0) wrong(at, "isi list tidak bisa diulang " + std::to_string(times) + " kali", "Pengulangnya harus 0 atau lebih.");
    Int room = MAX_SIZE;
    std::vector<V> out;
    const Items& items = items_of(v);
    if (Int size = items.size()) {
        if (times <= MAX_SIZE / size) out.reserve(times * size);
        for (Int t = 0; t < times; t++)
            for (Int i = 0; i < size; i++) out.push_back(copy_within(items[i], 0, room, at));
    }
    return list(std::move(out));
}
[[gnu::noinline]] V slow(Op op, const V& a, const V& b, int at) {
    V out;
    if (is_any_number(a) && is_any_number(b) && (a.kind == BIG || b.kind == BIG)) return calculate_big(op, a, b, at);
    if (is_number(a) && is_number(b)) {
        if (arithmetic(op, a, b, out)) return out;
        failure(op, a, b, at);
    }
    if (op == Eq) return V(equal(a, b, 0, at));
    if (op == Ne) return V(!equal(a, b, 0, at));
    if (op == Add && a.kind == TEXT && b.kind == TEXT) {
        Text* joined = new Text(text_of(a));
        joined->owners = 1;
        out = V(TEXT, joined);
        append(out, b, at);
        return out;
    }
    if (op == Add && a.kind == LIST && b.kind == LIST) {
        out = list(items_of(a).all());
        extend(out, b, at);
        return out;
    }
    if (op == Mul && a.kind == LIST && b.kind == INT) return repeat(a, b.i, at);
    if (is_comparison(op) && a.kind == b.kind && (a.kind == TEXT || a.kind == LIST || a.kind == RECORD)) {
        bool mixed = false;
        int found = order(a, b, 0, mixed);
        if (mixed) mismatch(op, a, b, at);
        return V(accepts(op, found));
    }
    if (a.kind == SET && b.kind == SET) {
        auto &x = set_of(a), &y = set_of(b);
        std::set<V, Less> r;
        auto into = std::inserter(r, r.end());
        if (op == BitOr) std::set_union(x.begin(), x.end(), y.begin(), y.end(), into, Less());
        else if (op == BitAnd) std::set_intersection(x.begin(), x.end(), y.begin(), y.end(), into, Less());
        else if (op == BitXor) std::set_symmetric_difference(x.begin(), x.end(), y.begin(), y.end(), into, Less());
        else if (op == Sub) std::set_difference(x.begin(), x.end(), y.begin(), y.end(), into, Less());
        else mismatch(op, a, b, at);
        return set_from(std::move(r));
    }
    mismatch(op, a, b, at);
}
template <Op op> inline V calc(Two t, int at) {
    Int r;
    if (t.a.kind == INT && t.b.kind == INT && whole(op, t.a.i, t.b.i, r)) return V(r);
    return slow(op, t.a, t.b, at);
}
template <Op op> inline bool test(Two t, int at) {
    if (t.a.kind == INT && t.b.kind == INT) return accepts(op, compare(t.a.i, t.b.i));
    return slow(op, t.a, t.b, at).i;
}
// Text or a list that nobody else refers to grows in place.
template <Op op> inline void update(V& target, const V& value, int at) {
    if (target.kind == INT && value.kind == INT && whole(op, target.i, value.i, target.i)) return;
    if (op == Add && target.kind == value.kind && target.kind >= TEXT && target.o != value.o && target.o->owners == 1) {
        if (target.kind == TEXT) return append(target, value, at);
        if (target.kind == LIST) return extend(target, value, at);
    }
    target = slow(op, target, value, at);
}
inline bool truth(const V& v, int at) {
    if (v.kind != BOOL) wrong(at, Str("di sini perlu benar/salah, tetapi isinya ") + type_name(v), "Tulis perbandingan, misalnya x > 0 atau x == \"ya\".");
    return v.i;
}
V negate(const V& v, int at) {
    if (v.kind == FLOAT) return V(-v.d);
    if (v.kind == BIG) return calculate_big(Sub, V(0), v, at);
    if (v.kind != INT) wrong(at, Str("tanda - tidak bisa dipakai untuk ") + type_name(v), "Pakai - di depan angka.");
    if (v.i == INT64_MIN) too_large(at);
    return V(-v.i);
}
bool invert_truth(const V& v, int at) {
    if (v.kind != BOOL) wrong(at, Str("tanda ! tidak bisa dipakai untuk ") + type_name(v), "Pakai ! di depan botul, sala, atau perbandingan dalam kurung.");
    return !v.i;
}
[[noreturn]] void no_bits(const Str& symbol, int at) {
    wrong(at, "tanda " + symbol + " tidak tersedia untuk big", "Bit hanya ada di angka biasa. Ubah dulu dengan angko(...).");
}
V invert(const V& v, int at) {
    if (v.kind == BIG) no_bits("~", at);
    if (v.kind != INT) wrong(at, Str("tanda ~ hanya untuk bilangan bulat, bukan ") + type_name(v), "Untuk membalik benar/salah, pakai !.");
    return V(~v.i);
}

