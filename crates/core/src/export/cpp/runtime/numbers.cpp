// ---- Numbers ----

// Whole numbers have one form only, and there is no infinity.
bool number(double n, V& out) {
    if (std::fabs(n) <= 9007199254740992.0 && std::trunc(n) == n) {
        out = V(Int(n));
        return true;
    }
    out = V(n);
    return std::isfinite(n);
}
V finite(double n, int at) {
    V out;
    if (!number(n, out)) too_large(at);
    return out;
}
bool is_number(const V& v) { return v.kind == INT || v.kind == FLOAT; }
double real(const V& v) { return v.kind == INT ? double(v.i) : v.d; }

template <class T> int compare(const T& a, const T& b) { return a < b ? -1 : b < a; }
int compare_mixed(Int a, double b) {
    const double end = 9223372036854775808.0;
    if (b >= end) return -1;
    if (b < -end) return 1;
    int whole = compare(a, Int(b));
    return whole ? whole : compare(std::trunc(b), b);
}
int compare_numbers(const V& a, const V& b) {
    if (a.kind == INT) return b.kind == INT ? compare(a.i, b.i) : compare_mixed(a.i, b.d);
    return b.kind == INT ? -compare_mixed(b.i, a.d) : compare(a.d, b.d);
}

