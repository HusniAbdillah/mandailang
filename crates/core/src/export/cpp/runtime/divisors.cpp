// ---- Divisors ----

uint64_t common_divisor(uint64_t a, uint64_t b) {
    while (b) std::swap(a %= b, b);
    return a;
}
uint64_t size_of_whole(const char* name, const V& v, int at) {
    if (v.kind != INT)
        wrong(at, Str(name) + "(...) memerlukan bilangan bulat, bukan " + (v.kind == FLOAT ? show(v) : Str(type_name(v))), Str("Contoh: ") + name + "(12, 18).");
    return v.i < 0 ? -uint64_t(v.i) : v.i;
}
V big_size(const char* name, const V& v, int at) {
    if (v.kind != BIG) size_of_whole(name, v, at);
    return calculate_big(compare_big(v, V(0)) < 0 ? Sub : Add, V(0), v, at);
}
V big_divisor(V a, V b, int at) {
    while (!big_of(b).digits.empty()) {
        V rest = calculate_big(Rem, a, b, at);
        a = std::move(b), b = std::move(rest);
    }
    return a;
}
bool has_big(const std::vector<V>& all) {
    return std::any_of(all.begin(), all.end(), [](const V& v) { return v.kind == BIG; });
}
std::vector<V> whole_numbers(const char* name, V* a, int count, int at) {
    if (count == 1 && (a[0].kind == INT || a[0].kind == BIG)) return {a[0]};
    return arguments(name, a, count, Str(name) + "(d) atau " + name + "(12, 18)", at);
}
V run_gcd(V* a, int count, int at) {
    std::vector<V> all = whole_numbers("gcd", a, count, at);
    if (has_big(all)) {
        V total = big_size("gcd", all[0], at);
        for (size_t i = 1; i < all.size(); i++) total = big_divisor(total, big_size("gcd", all[i], at), at);
        return total;
    }
    uint64_t total = size_of_whole("gcd", all[0], at);
    for (size_t i = 1; i < all.size(); i++) total = common_divisor(total, size_of_whole("gcd", all[i], at));
    if (total > INT64_MAX) too_large(at);
    return V(Int(total));
}
V run_lcm(V* a, int count, int at) {
    std::vector<V> all = whole_numbers("lcm", a, count, at);
    if (has_big(all)) {
        V total = big_size("lcm", all[0], at);
        for (size_t i = 1; i < all.size(); i++) {
            V size = big_size("lcm", all[i], at), divisor = big_divisor(total, size, at);
            if (big_of(divisor).digits.empty()) total = divisor;
            else total = calculate_big(Mul, calculate_big(FloorDiv, total, divisor, at), size, at);
        }
        return total;
    }
    uint64_t total = size_of_whole("lcm", all[0], at);
    for (size_t i = 1; i < all.size(); i++) {
        uint64_t size = size_of_whole("lcm", all[i], at), divisor = common_divisor(total, size);
        if (divisor && __builtin_mul_overflow(total / divisor, size, &total)) too_large(at);
    }
    if (total > INT64_MAX) too_large(at);
    return V(Int(total));
}

