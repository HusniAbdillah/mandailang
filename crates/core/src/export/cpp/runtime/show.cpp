// ---- Writing values ----

// The fewest digits that still mean this very number, without an exponent.
Str decimal(double n) {
    char buffer[40];
    int digits = 0;
    do snprintf(buffer, sizeof buffer, "%.*e", digits, n);
    while (strtod(buffer, nullptr) != n && ++digits < 17);
    Str s(buffer), sign = s[0] == '-' ? "-" : "";
    size_t e = s.find('e');
    int point = atoi(s.c_str() + e + 1) + 1;
    s = s.substr(sign.size(), e - sign.size());
    if (s.size() > 1) s.erase(1, 1);
    if (point <= 0) return sign + "0." + Str(-point, '0') + s;
    if (size_t(point) >= s.size()) return sign + s + Str(point - s.size(), '0');
    return sign + s.substr(0, point) + "." + s.substr(point);
}
void write_quoted(Str& out, const Str& s) {
    out += '"';
    for (char c : s) {
        if (c == '"' || c == '\\') out += '\\', out += c;
        else if (c == '\n') out += "\\n";
        else if (c == '\t') out += "\\t";
        else out += c;
    }
    out += '"';
}
void write(Str& out, const V& v, std::vector<Object*>& parents) {
    const char *open = "{", *close = "}";
    switch (v.kind) {
        case UNSET: case NOTHING: return;
        case EMPTY: out += "kosong"; return;
        case BOOL: out += v.i ? "botul" : "sala"; return;
        case INT: out += std::to_string(v.i); return;
        case BIG: {
            const Digits& digits = big_of(v).digits;
            if (big_of(v).negative) out += '-';
            out += std::to_string(digits.empty() ? 0 : digits.back());
            for (size_t i = digits.size(); i > 1; i--) out += std::to_string(BASE + digits[i - 2]).substr(1);
            return;
        }
        case FLOAT: out += decimal(v.d); return;
        case TEXT:
            if (parents.empty()) out += text_of(v).s;
            else write_quoted(out, text_of(v).s);
            return;
        case FUNCTION:
            out += "karejo";
            if (strcmp(function_of(v).name, "karejo")) out += Str(" ") + function_of(v).name;
            return;
        case LIST: open = "[", close = "]"; break;
        case SET:
            if (set_of(v).empty()) {
                out += "lugut()";
                return;
            }
            break;
        case MULTISET: open = "multiset([", close = "])"; break;
        case HEAP: open = "heap([", close = "])"; break;
        case RECORD: out += record_of(v).shape->name, open = "(", close = ")"; break;
        case MAP: break;
    }
    out += open;
    if (std::count(parents.begin(), parents.end(), v.o) || parents.size() >= size_t(MAX_SHOWN)) {
        out += "...";
    } else {
        parents.push_back(v.o);
        const char* comma = "";
        auto item = [&](const V& item) {
            out += comma, comma = ", ";
            write(out, item, parents);
        };
        if (v.kind == LIST) {
            for (size_t i = 0; i < items_of(v).size(); i++) item(items_of(v)[i]);
        } else if (v.kind == SET) {
            for (const V& x : set_of(v)) item(x);
        } else if (v.kind == MULTISET) {
            for (auto& entry : multiset_of(v).counts)
                for (Int i = 0; i < entry.second; i++) item(entry.first);
        } else if (v.kind == HEAP) {
            std::vector<V> sorted = heap_of(v);
            std::sort(sorted.begin(), sorted.end(), Less());
            for (const V& x : sorted) item(x);
        } else if (v.kind == MAP) {
            for (auto& entry : map_of(v)) {
                item(entry.first);
                out += ": ";
                write(out, entry.second, parents);
            }
        } else {
            for (size_t i = 0; i < record_of(v).fields.size(); i++) {
                out += comma, comma = ", ";
                out += text_of(record_of(v).shape->fields[i]).s + ": ";
                write(out, record_of(v).fields[i], parents);
            }
        }
        parents.pop_back();
    }
    out += close;
}
Str show(const V& v) {
    Str out;
    std::vector<Object*> parents;
    write(out, v, parents);
    return out;
}

