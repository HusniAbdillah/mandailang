// ---- Characters ----

unsigned next_character(const Str& s, size_t& at) {
    unsigned char first = s[at++];
    if (first < 0x80) return first;
    unsigned c = first >= 0xF0 ? first & 7 : first >= 0xE0 ? first & 15 : first & 31;
    while (at < s.size() && !starts_character(s[at])) c = c << 6 | (s[at++] & 63);
    return c;
}
void put_character(Str& out, unsigned c) {
    if (c < 0x80) {
        out += char(c);
        return;
    }
    if (c < 0x800) {
        out += char(0xC0 | c >> 6);
    } else {
        if (c < 0x10000) {
            out += char(0xE0 | c >> 12);
        } else {
            out += char(0xF0 | c >> 18);
            out += char(0x80 | (c >> 12 & 63));
        }
        out += char(0x80 | (c >> 6 & 63));
    }
    out += char(0x80 | (c & 63));
}
V character(unsigned c) {
    static V ascii[128];
    if (c >= 128 || ascii[c].kind == UNSET) {
        Str s;
        put_character(s, c);
        V v = text(s);
        if (c >= 128) return v;
        ascii[c] = v;
    }
    return ascii[c];
}
std::vector<V> characters(const Str& s) {
    std::vector<V> out;
    for (size_t at = 0; at < s.size();) out.push_back(character(next_character(s, at)));
    return out;
}
// Where the character at a position starts.
size_t offset(const Text& t, Int position) {
    if (size_t(t.length) == t.s.size()) return position;
    size_t at = 0;
    while (position-- > 0) next_character(t.s, at);
    return at;
}
bool is_space(unsigned c) {
    return (c >= 9 && c <= 13) || c == 32 || c == 0x85 || c == 0xA0 || c == 0x1680 || (c >= 0x2000 && c <= 0x200A) ||
           c == 0x2028 || c == 0x2029 || c == 0x202F || c == 0x205F || c == 0x3000;
}
Str trimmed(const Str& s) {
    size_t from = 0, to = 0;
    bool started = false;
    for (size_t at = 0; at < s.size();) {
        size_t start = at;
        if (is_space(next_character(s, at))) continue;
        if (!started) from = start, started = true;
        to = at;
    }
    return s.substr(from, to - from);
}
// Covers ASCII and the accented letters of Western Europe.
Str with_case(const Str& s, bool upper) {
    Str out;
    for (size_t at = 0; at < s.size();) {
        unsigned c = next_character(s, at);
        if (upper && ((c >= 'a' && c <= 'z') || (c >= 0xE0 && c <= 0xFE && c != 0xF7))) c -= 32;
        if (!upper && ((c >= 'A' && c <= 'Z') || (c >= 0xC0 && c <= 0xDE && c != 0xD7))) c += 32;
        put_character(out, c);
    }
    return out;
}

