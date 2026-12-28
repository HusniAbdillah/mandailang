// ---- Calls ----

int calls = 0;
struct Frame {
    Frame(const char* name, int at) {
        if (calls >= MAX_CALLS)
            limit(at, Str(name) + "(...) memanggil bertingkat lebih dari 100.000 kali", Str("Pastikan ") + name + " punya syarat untuk berhenti memanggil dirinya.");
        calls++;
    }
    ~Frame() { calls--; }
};
V call(const Builtin& f, V* args, int count, int at) {
    if (count < f.fewest || count > f.most) arity(at, f.name, f.fewest, f.most, count);
    return f.run(args, count, at);
}
V construct(const Shape& shape, V* args, int count, int at) {
    int wanted = shape.fields.size();
    if (count != wanted) arity(at, shape.name, wanted, wanted, count);
    return record(shape, std::vector<V>(std::make_move_iterator(args), std::make_move_iterator(args + count)));
}
V call(const V& callee, V* args, int count, int at) {
    if (callee.kind != FUNCTION)
        wrong(at, Str(type_name(callee)) + " tidak bisa dipanggil seperti fungsi",
              is_number(callee) ? "Untuk mengalikan, pakai *." : "Yang bisa dipanggil adalah karejo, bontuk, dan fungsi bawaan.");
    V f = callee;  // the call may replace the variable it came from
    const Function& known = function_of(f);
    if (known.builtin) return call(*known.builtin, args, count, at);
    if (known.shape) return construct(*known.shape, args, count, at);
    if (count < known.required || count > known.params) arity(at, known.name, known.required, known.params, count);
    if (count == known.params) return known.code(args, known.taken.data(), at);
    // The function gives the missing ones their values itself.
    std::vector<V> all(args, args + count);
    all.resize(known.params);
    return known.code(all.data(), known.taken.data(), at);
}
// A variable that holds a function goes before a function of that name.
template <int N> struct Named {
    V variable;
    Args<N> args;
    V call(const V& other, const char* name, const char* hint, int at) {
        if (variable.kind != FUNCTION && other.kind == FUNCTION) return mdl::call(other, args, N, at);
        if (variable.kind == UNSET) undefined(name, hint, at);
        return mdl::call(variable, args, N, at);
    }
};
inline V need(V v, const char* name, bool builtin, int at) {
    if (v.kind == NOTHING)
        wrong(at, Str(name) + "(...) tidak mengembalikan nilai",
              builtin ? Str("Panggil ") + name + "(...) di baris sendiri, lalu pakai listnya."
                      : Str("Tambahkan mulak di dalam ") + name + ", atau panggil di baris sendiri.");
    return v;
}
V missing;  // never has a value
inline V& known(V& variable, const char* name, const char* hint, int at) {
    if (variable.kind == UNSET) undefined(name, hint, at);
    return variable;
}

