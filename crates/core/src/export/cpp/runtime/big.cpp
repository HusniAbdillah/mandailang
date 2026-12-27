// ---- Whole numbers of any length ----

// Without zeros at the end, so 0 has no digits.
V big_from(bool negative, Digits digits, int at) {
    while (!digits.empty() && !digits.back()) digits.pop_back();
    if (digits.size() > 11112) long_big(at);
    Big* b = new Big;
    b->negative = negative && !digits.empty();
    b->digits = std::move(digits);
    return V(BIG, b);
}
Digits digits_from(uint64_t n) {
    Digits out;
    for (; n; n /= BASE) out.push_back(n % BASE);
    return out;
}
int compare_digits(const Digits& a, const Digits& b) {
    if (a.size() != b.size()) return a.size() < b.size() ? -1 : 1;
    for (size_t i = a.size(); i--;)
        if (a[i] != b[i]) return a[i] < b[i] ? -1 : 1;
    return 0;
}
Digits add_digits(const Digits& a, const Digits& b) {
    Digits out;
    uint64_t sum = 0;
    for (size_t i = 0; i < a.size() || i < b.size() || sum; i++, sum /= BASE) {
        sum += uint64_t(i < a.size() ? a[i] : 0) + (i < b.size() ? b[i] : 0);
        out.push_back(sum % BASE);
    }
    return out;
}
// `a` is not the smaller one.
Digits subtract_digits(Digits a, const Digits& b) {
    Int borrow = 0;
    for (size_t i = 0; i < a.size(); i++) {
        Int digit = Int(a[i]) - (i < b.size() ? b[i] : 0) - borrow;
        borrow = digit < 0;
        a[i] = digit + borrow * BASE;
    }
    return a;
}
// Dividing takes most of the time, so a whole column is summed up first.
Digits multiply_digits(const Digits& a, const Digits& b) {
    const uint64_t full = 8 * BASE * BASE;
    Digits out;
    uint64_t sum = 0;
    for (size_t column = 0; column + 1 < a.size() + b.size(); column++) {
        uint64_t carry = 0;
        for (size_t i = column < b.size() ? 0 : column - b.size() + 1; i <= column && i < a.size(); i++) {
            sum += uint64_t(a[i]) * b[column - i];
            if (sum >= full) sum -= full, carry += full / BASE;
        }
        out.push_back(sum % BASE);
        sum = sum / BASE + carry;
    }
    for (; sum; sum /= BASE) out.push_back(sum % BASE);
    return out;
}
uint32_t divide_by_digit(Digits& a, uint32_t by) {
    uint64_t rest = 0;
    for (size_t i = a.size(); i--;) {
        rest = rest * BASE + a[i];
        a[i] = rest / by;
        rest %= by;
    }
    return rest;
}
// Long division as on paper; `a` becomes the remainder.
Digits divide_digits(Digits& a, Digits b) {
    if (compare_digits(a, b) < 0) return {};
    if (b.size() == 1) {
        Digits quotient = a;
        a = digits_from(divide_by_digit(quotient, b[0]));
        return quotient;
    }
    // With a large first digit, a guess is at most two too high.
    uint32_t factor = BASE / (b.back() + 1);
    size_t size = b.size(), length = a.size();
    a = multiply_digits(a, {factor}), b = multiply_digits(b, {factor});
    a.resize(length + 1);
    uint64_t first = b[size - 1], second = b[size - 2];
    Digits quotient(length + 1 - size);
    for (size_t at = quotient.size(); at--;) {
        uint64_t part = a[at + size] * uint64_t(BASE) + a[at + size - 1], guess = part / first, left = part % first;
        while (left < BASE && (guess >= BASE || guess * second > left * BASE + a[at + size - 2])) guess--, left += first;
        Int carry = 0;
        for (size_t i = 0; i <= size; i++) {
            carry += i < size ? b[i] * guess : 0;
            Int digit = Int(a[at + i]) - carry % BASE;
            carry = carry / BASE + (digit < 0);
            a[at + i] = digit < 0 ? digit + BASE : digit;
        }
        if (carry) {
            guess--, carry = 0;
            for (size_t i = 0; i <= size; i++, carry /= BASE) {
                carry += Int(a[at + i]) + (i < size ? b[i] : 0);
                a[at + i] = carry % BASE;
            }
        }
        quotient[at] = guess;
    }
    divide_by_digit(a, factor);
    return quotient;
}

// A `big` or an ordinary whole number as a `big`.
V big_value(const V& v) {
    return v.kind == BIG ? v : big_from(v.i < 0, digits_from(v.i < 0 ? -uint64_t(v.i) : v.i), 0);
}
int compare_big_values(const V& a, const V& b) {
    if (a.kind == FLOAT) return -compare_big_values(b, a);
    if (b.kind == FLOAT) {
        double size = std::fabs(std::trunc(b.d));
        int exponent;
        Digits digits = digits_from(std::ldexp(std::frexp(size, &exponent), 53));
        if (exponent < 53) digits = digits_from(size);
        while (exponent-- > 53) digits = add_digits(digits, digits);
        int found = compare_big_values(a, big_from(b.d < 0, digits, 0));
        return found ? found : compare(std::trunc(b.d), b.d);
    }
    V x = big_value(a), y = big_value(b);
    if (big_of(x).negative != big_of(y).negative) return big_of(x).negative ? -1 : 1;
    int found = compare_digits(big_of(x).digits, big_of(y).digits);
    return big_of(x).negative ? -found : found;
}
V multiply_big(const V& a, const V& b, int at) {
    if (big_of(a).digits.size() + big_of(b).digits.size() > 11113) long_big(at);
    return big_from(big_of(a).negative != big_of(b).negative, multiply_digits(big_of(a).digits, big_of(b).digits), at);
}
V calculate_with_big(int op, const V& a, const V& b, int at) {
    if (is_comparison(Op(op))) return V(accepts(Op(op), compare_big_values(a, b)));
    if (a.kind == FLOAT || b.kind == FLOAT)
        wrong(at, Str("tanda ") + SYMBOLS[op] + " untuk big memerlukan bilangan bulat", "Bulatkan dulu dengan round(...), atau pakai // 1.");
    V u = big_value(a), v = big_value(b);
    const Big &x = big_of(u), &y = big_of(v);
    switch (op) {
        case Add: case Sub: {
            bool negative = y.negative != (op == Sub);
            if (x.negative == negative || y.digits.empty()) return big_from(x.negative, add_digits(x.digits, y.digits), at);
            if (compare_digits(x.digits, y.digits) < 0) return big_from(negative, subtract_digits(y.digits, x.digits), at);
            return big_from(x.negative, subtract_digits(x.digits, y.digits), at);
        }
        case Mul: return multiply_big(u, v, at);
        case Div: case FloorDiv: case Rem: {
            if (y.digits.empty()) divide_by_zero(at);
            Digits rest = x.digits, quotient = divide_digits(rest, y.digits);
            V left = big_from(x.negative, rest, at);
            if (op == Rem) return left;
            if (op == Div && !big_of(left).digits.empty()) wrong(at, "hasil bagi big ini bukan bilangan bulat", "Pakai // untuk hasil baginya dan % untuk sisanya.");
            return big_from(x.negative != y.negative, quotient, at);
        }
        case Pow: {
            if (y.negative) wrong(at, "big tidak bisa dipangkatkan dengan angka negatif", "Pangkatnya harus 0 atau lebih.");
            if (compare_big_values(v, V(Int(INT64_MAX))) > 0) long_big(at);
            Int times = whole_of_big(v, at);
            for (V result = big_value(V(1)), square = u;; square = multiply_big(square, square, at)) {
                if (times % 2) result = multiply_big(result, square, at);
                if (!(times /= 2)) return result;
            }
        }
        default: no_bits(SYMBOLS[op], at);
    }
}
V to_big(const V& v, int at) {
    if (v.kind == BIG || v.kind == INT) return big_value(v);
    if (v.kind == FLOAT) wrong(at, "big(...) memerlukan bilangan bulat, bukan " + show(v), "Bulatkan dulu dengan round(...), atau pakai // 1.");
    if (v.kind != TEXT) wrong_type(at, "big", "teks atau bilangan bulat", v, "big(\"123456789012345678901234567890\")");
    Str s = trimmed(text_of(v).s);
    bool negative = s[0] == '-';
    s.erase(0, negative);
    if (s.empty() || s.find_first_not_of("0123456789") != Str::npos)
        fail(at, INPUT, "inda bisa manjadi big: \"" + text_of(v).s + "\"", "\"" + text_of(v).s + "\" bukan bilangan bulat", "Tulis angka 0 sampai 9 saja, boleh diawali tanda minus.");
    Digits digits;
    for (size_t end = s.size(); end; end -= std::min<size_t>(end, 9)) {
        size_t start = end < 9 ? 0 : end - 9;
        digits.push_back(atoi(s.substr(start, end - start).c_str()));
    }
    return big_from(negative, digits, at);
}
V run_big(V* a, int, int at) {
    compare_big = compare_big_values, calculate_big = calculate_with_big;
    if (a[0].kind != LIST) return to_big(a[0], at);
    std::vector<V> out = items_of(a[0]).all();
    for (V& x : out) x = to_big(x, at);
    return list(std::move(out));
}

