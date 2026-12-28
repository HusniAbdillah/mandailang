// ---- Input and output ----

Str output;
void flush() {
    fwrite(output.data(), 1, output.size(), stdout);
    fflush(stdout);
    output.clear();
}
void write(const V& v) {
    if (v.kind == INT) output += std::to_string(v.i);
    else output += show(v);
    if (output.size() > 1 << 16) flush();
}
void print(const V& v) {
    write(v);
    output += '\n';
}
V ask(const V& prompt, int at) {
    output += show(prompt);
    if (std::cin.rdbuf()->in_avail() <= 0) flush();
    Str line;
    if (!std::getline(std::cin, line))
        fail(at, INPUT, "inda adong isi na", "sapai menunggu jawaban, tetapi input sudah habis", "Jalankan program lagi dan ketik jawabannya.");
    while (!line.empty() && line.back() == '\r') line.pop_back();
    if (line.compare(0, 3, "\xEF\xBB\xBF") == 0) line.erase(0, 3);
    return text(line);
}
V concat(V* parts, int count, int at) {
    Str out;
    for (int i = 0; i < count; i++) {
        out += show(parts[i]);
        if (Int(out.size()) > MAX_SIZE) long_text(at);
    }
    return text(out);
}
V list_of(V* items, int count) { return list(std::vector<V>(std::make_move_iterator(items), std::make_move_iterator(items + count))); }
V set_with(V* items, int count, int at) {
    std::set<V, Less> out;
    for (int i = 0; i < count; i++) out.insert(key(items[i], at));
    return set_from(std::move(out));
}
V map_with(V* pairs, int count, int at) {
    std::map<V, V, Less> out;
    for (int i = 0; i < count; i += 2) out[key(pairs[i], at)] = pairs[i + 1];
    return map_from(std::move(out));
}

