// ---- Running ----

struct File {
    int first_line;
    const char* name;
};
extern const std::vector<File> files;
void program();

// The file a line belongs to, unless it is the main program.
const char* place(int& line) {
    for (size_t i = files.size(); i-- > 0;)
        if (files[i].first_line <= line) {
            line -= files[i].first_line - 1;
            return files[i].name;
        }
    return nullptr;
}
Str code_name(int code) { return Str(code < 10 ? "MDL00" : "MDL0") + std::to_string(code); }
// What `anggo sala e` puts in `e`.
V caught(Error e) {
    std::map<V, V, Less> entries;
    if (const char* file = place(e.line)) entries[text("file")] = text(file);
    entries[text("kode")] = text(code_name(e.code));
    entries[text("pesan")] = text(e.message);
    entries[text("arti")] = text(e.meaning);
    entries[text("saran")] = text(e.hint);
    entries[text("baris")] = V(e.line);
    return map_from(std::move(entries));
}
// Leaves at once, since freeing every value would only take time.
[[noreturn]] void run() {
    int result = 0;
    try {
        program();
        flush();
    } catch (Error& e) {
        flush();
        const char* file = place(e.line);
        fprintf(stderr, "Sala [%s] %s%sbaris %d: %s\n  Artinya: %s.\n  Saran: %s\n", code_name(e.code).c_str(), file ? file : "", file ? " " : "",
                e.line, e.message.c_str(), e.meaning.c_str(), e.hint.c_str());
        fflush(stderr);
        result = 1;
    }
    std::_Exit(result);
}

