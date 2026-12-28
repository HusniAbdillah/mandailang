// ---- Errors ----

const Int MAX_SIZE = 10000000;
const int MAX_CALLS = 100000, MAX_DEPTH = 200, MAX_SHOWN = 100;

enum Reason { NAME = 2, TYPE, DIVISION, ARITY, INDEX, LIMIT, INPUT, REFUSED };

struct Error {
    int code, line;
    Str message, meaning, hint;
};

// `at` is always the line to report.
[[noreturn, gnu::cold, gnu::noinline]] void fail(int at, Reason code, Str message, Str meaning, Str hint) {
    throw Error{code, at, message, meaning, hint};
}
[[noreturn]] void wrong(int at, Str meaning, Str hint) { fail(at, TYPE, "inda sarupo jenis na", meaning, hint); }
[[noreturn]] void limit(int at, Str meaning, Str hint) { fail(at, LIMIT, "madung malewati batas", meaning, hint); }
[[noreturn]] void too_large(int at) {
    limit(at, "hasil hitungannya terlalu besar",
          "Bilangan bulat paling besar adalah 9223372036854775807. Untuk sisa bagi, pakai % setelah tiap perkalian. Untuk yang lebih besar, pakai big(...).");
}
[[noreturn]] void long_big(int at) { limit(at, "bilangannya lebih dari 100.000 angka", "Untuk sisa bagi, pakai % setelah tiap perkalian."); }
[[noreturn]] void long_text(int at) { limit(at, "teksnya terlalu panjang", "Periksa perulangan yang terus menyambung teks."); }
[[noreturn]] void long_list(int at) { limit(at, "isi listnya terlalu banyak", "Periksa perulangan yang terus menambah isi list."); }
[[noreturn]] void too_deep(int at) { limit(at, "nilai yang disalin bertingkat terlalu dalam", "Buat isinya satu per satu di dalam satiop."); }
[[noreturn]] void divide_by_zero(int at) {
    fail(at, DIVISION, "inda bisa mambagi tu nol", "angka tidak bisa dibagi nol", "Periksa pembaginya dengan anggo sebelum membagi.");
}
[[noreturn]] void undefined(const char* name, const char* hint, int at) {
    fail(at, NAME, Str("inda adong goar \"") + name + "\"", Str("nama \"") + name + "\" belum dibuat", hint);
}
[[noreturn]] void arity(int at, Str name, int fewest, int most, int given) {
    Str wanted = std::to_string(fewest);
    if (most == INT32_MAX) wanted = "paling sedikit " + wanted;
    else if (fewest < most) wanted += (fewest + 1 == most ? " atau " : " sampai ") + std::to_string(most);
    fail(at, ARITY, "inda sarupo etongan ni isi na",
         name + " memerlukan " + wanted + " argumen, tetapi diberi " + std::to_string(given),
         "Isi tanda kurung " + name + "(...) dengan " + wanted + " nilai.");
}
[[noreturn]] void empty_list(int at, Str name) {
    fail(at, INDEX, "inda adong isi na", "list untuk " + name + "(...) masih kosong", "Periksa dulu dengan bahat(list) > 0.");
}
[[noreturn]] void missing_key(int at, Str key) {
    fail(at, INDEX, "inda adong isi i indeks " + key, "map ini tidak punya kunci " + key,
         "Periksa dulu dengan adong(map, kunci), atau pakai isi(map, kunci, nilai_lain).");
}

