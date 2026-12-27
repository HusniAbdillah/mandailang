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
std::vector<V> whole_numbers(const char* name, V* a, int count, int at) {
    if (count == 1 && a[0].kind == INT) return {a[0]};
    return arguments(name, a, count, Str(name) + "(d) atau " + name + "(12, 18)", at);
}
V run_gcd(V* a, int count, int at) {
    std::vector<V> all = whole_numbers("gcd", a, count, at);
    uint64_t total = size_of_whole("gcd", all[0], at);
    for (size_t i = 1; i < all.size(); i++) total = common_divisor(total, size_of_whole("gcd", all[i], at));
    if (total > INT64_MAX) too_large(at);
    return V(Int(total));
}
V run_lcm(V* a, int count, int at) {
    std::vector<V> all = whole_numbers("lcm", a, count, at);
    uint64_t total = size_of_whole("lcm", all[0], at);
    for (size_t i = 1; i < all.size(); i++) {
        uint64_t size = size_of_whole("lcm", all[i], at), divisor = common_divisor(total, size);
        if (divisor && __builtin_mul_overflow(total / divisor, size, &total)) too_large(at);
    }
    if (total > INT64_MAX) too_large(at);
    return V(Int(total));
}

