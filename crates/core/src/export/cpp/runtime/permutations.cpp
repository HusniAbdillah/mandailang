// ---- Permutations ----

// False if the items were in their last order and are now in their first.
bool advance(const char* name, Items& items, int at) {
    bool mixed = false;
    auto rises = [&](size_t a, size_t b) { return order(items[a], items[b], 0, mixed) < 0; };
    size_t start = items.size(), larger = items.size();
    if (start) start--;
    while (start && !rises(start - 1, start)) start--;
    if (start)
        do larger--;
        while (larger > start && !rises(start - 1, larger));
    if (mixed) not_comparable(name, at);
    if (start) std::swap(items[start - 1], items[larger]);
    for (size_t i = start, j = items.size(); i + 1 < j; i++) std::swap(items[i], items[--j]);
    return start;
}
V run_next_permutation(V* a, int, int at) {
    return V(advance("next_permutation", need_list("next_permutation", a[0], "next_permutation(d)", at), at));
}
V run_permutations(V* a, int, int at) {
    std::vector<V> items = every("permutations", a[0], at), out;
    bool mixed = false;
    std::stable_sort(items.begin(), items.end(), [&](const V& a, const V& b) { return order(a, b, 0, mixed) < 0; });
    if (mixed) not_comparable("permutations", at);
    Int count = 1, alike = 1, size = items.size();
    for (Int i = 1; i < size; i++) {
        alike = same_key(items[i - 1], items[i]) ? alike + 1 : 1;
        count = count * (i + 1) / alike;
        if (count * (size + 1) > MAX_SIZE) long_list(at);
    }
    Items current(std::move(items));
    do out.push_back(list(current.all()));
    while (advance("permutations", current, at));
    return list(std::move(out));
}

