// ---- Values ----

enum Kind : int { UNSET, NOTHING, EMPTY, BOOL, INT, FLOAT, BIG, TEXT, LIST, MAP, SET, MULTISET, HEAP, RECORD, FUNCTION };

struct Object {
    Int owners = 1;
};

struct V {
    Kind kind;
    union {
        Int i;
        double d;
        Object* o;
    };
    V(Kind k = UNSET) : kind(k), i(0) {}
    V(bool b) : kind(BOOL), i(b) {}
    V(int n) : kind(INT), i(n) {}
    V(Int n) : kind(INT), i(n) {}
    V(double n) : kind(FLOAT), d(n) {}
    V(Kind k, Object* object) : kind(k), o(object) {}
    V(const void*) = delete;
    V(const V& other) : kind(other.kind), i(other.i) {
        if (kind >= BIG) ++o->owners;
    }
    V(V&& other) noexcept : kind(other.kind), i(other.i) { other.kind = UNSET; }
    V& operator=(V other) noexcept {
        std::swap(kind, other.kind);
        std::swap(i, other.i);
        return *this;
    }
    ~V() {
        if (kind >= BIG && --o->owners == 0) destroy();
    }
    void destroy();
};

// Open at both ends, like a deque, but small while it is empty.
class Items {
    std::vector<V> room;
    size_t head = 0, count = 0;
    void grow() {
        std::vector<V> larger(std::max<size_t>(4, room.size() * 2));
        for (size_t i = 0; i < count; i++) larger[i] = std::move((*this)[i]);
        room.swap(larger);
        head = 0;
    }

  public:
    Items() {}
    explicit Items(std::vector<V> items) : room(std::move(items)), count(room.size()) {}
    size_t size() const { return count; }
    V& operator[](size_t i) {
        i += head;
        return room[i < room.size() ? i : i - room.size()];
    }
    const V& operator[](size_t i) const { return const_cast<Items&>(*this)[i]; }
    void push(V item) {
        if (count == room.size()) grow();
        count++;
        (*this)[count - 1] = std::move(item);
    }
    void insert(size_t at, V item) {
        if (count == room.size()) grow();
        count++;
        if (at < count / 2) {
            head = (head ? head : room.size()) - 1;
            for (size_t i = 0; i < at; i++) (*this)[i] = std::move((*this)[i + 1]);
        } else {
            for (size_t i = count - 1; i > at; i--) (*this)[i] = std::move((*this)[i - 1]);
        }
        (*this)[at] = std::move(item);
    }
    V remove(size_t at) {
        V item = std::move((*this)[at]);
        if (at < count / 2) {
            for (size_t i = at; i > 0; i--) (*this)[i] = std::move((*this)[i - 1]);
            head = head + 1 == room.size() ? 0 : head + 1;
        } else {
            for (size_t i = at; i + 1 < count; i++) (*this)[i] = std::move((*this)[i + 1]);
        }
        count--;
        return item;
    }
    std::vector<V> copy(size_t from, size_t to) const {
        std::vector<V> out;
        out.reserve(to - from);
        for (size_t i = from; i < to; i++) out.push_back((*this)[i]);
        return out;
    }
    std::vector<V> all() const { return copy(0, count); }
};

int order(const V& a, const V& b, int depth, bool& mixed);

struct Less {
    bool operator()(const V& a, const V& b) const {
        bool mixed = false;
        return order(a, b, 0, mixed) < 0;
    }
};
struct Greater {
    bool operator()(const V& a, const V& b) const { return Less()(b, a); }
};

// `code` gets the arguments, the variables a function took along, and the line.
typedef V (*Code)(V* args, const V* taken, int at);
struct Builtin {
    const char* name;
    V (*run)(V* args, int count, int at);
    int fewest, most;
};
struct Shape {
    const char* name;
    std::vector<V> fields;
};

// Digits in base 10^9, the lowest first.
typedef std::vector<uint32_t> Digits;
const Int BASE = 1000000000;
struct Big : Object {
    bool negative;
    Digits digits;
};
struct Text : Object {
    Str s;
    Int length;  // in characters
};
struct List : Object {
    Items items;
};
struct Map : Object {
    std::map<V, V, Less> entries;
};
struct Set : Object {
    std::set<V, Less> items;
};
// How often each item is in it.
struct Multiset : Object {
    std::map<V, Int, Less> counts;
    Int size = 0;
};
struct Heap : Object {
    std::vector<V> items;
};
struct Record : Object {
    const Shape* shape;
    std::vector<V> fields;
};
struct Function : Object {
    const char* name;
    int required, params;
    Code code;
    const Builtin* builtin;
    const Shape* shape;
    std::vector<V> taken;
};

inline Big& big_of(const V& v) { return *static_cast<Big*>(v.o); }
inline Text& text_of(const V& v) { return *static_cast<Text*>(v.o); }
inline Items& items_of(const V& v) { return static_cast<List*>(v.o)->items; }
inline std::map<V, V, Less>& map_of(const V& v) { return static_cast<Map*>(v.o)->entries; }
inline std::set<V, Less>& set_of(const V& v) { return static_cast<Set*>(v.o)->items; }
inline Multiset& multiset_of(const V& v) { return *static_cast<Multiset*>(v.o); }
inline std::vector<V>& heap_of(const V& v) { return static_cast<Heap*>(v.o)->items; }
inline Record& record_of(const V& v) { return *static_cast<Record*>(v.o); }
inline Function& function_of(const V& v) { return *static_cast<Function*>(v.o); }

[[gnu::noinline]] void V::destroy() {
    switch (kind) {
        case BIG: delete &big_of(*this); break;
        case TEXT: delete &text_of(*this); break;
        case LIST: delete static_cast<List*>(o); break;
        case MAP: delete static_cast<Map*>(o); break;
        case SET: delete static_cast<Set*>(o); break;
        case MULTISET: delete &multiset_of(*this); break;
        case HEAP: delete static_cast<Heap*>(o); break;
        case RECORD: delete &record_of(*this); break;
        default: delete &function_of(*this);
    }
}

bool starts_character(char c) { return (c & 0xC0) != 0x80; }

V text(Str s) {
    Text* t = new Text;
    t->length = std::count_if(s.begin(), s.end(), starts_character);
    t->s = std::move(s);
    return V(TEXT, t);
}
V list(std::vector<V> items) {
    List* l = new List;
    l->items = Items(std::move(items));
    return V(LIST, l);
}
V map_from(std::map<V, V, Less> entries) {
    Map* m = new Map;
    m->entries = std::move(entries);
    return V(MAP, m);
}
V set_from(std::set<V, Less> items) {
    Set* s = new Set;
    s->items = std::move(items);
    return V(SET, s);
}
V heap_from(std::vector<V> items) {
    Heap* h = new Heap;
    h->items = std::move(items);
    std::make_heap(h->items.begin(), h->items.end(), Greater());
    return V(HEAP, h);
}
V record(const Shape& shape, std::vector<V> fields) {
    Record* r = new Record;
    r->shape = &shape;
    r->fields = std::move(fields);
    return V(RECORD, r);
}
V function(const char* name, Code code, int required, int params, std::vector<V> taken = {}) {
    Function* f = new Function;
    f->name = name, f->code = code, f->required = required, f->params = params, f->builtin = nullptr, f->shape = nullptr;
    f->taken = std::move(taken);
    return V(FUNCTION, f);
}
V function(const Builtin& builtin) {
    V f = function(builtin.name, nullptr, 0, 0);
    function_of(f).builtin = &builtin;
    return f;
}
V function(const Shape& shape) {
    V f = function(shape.name, nullptr, 0, 0);
    function_of(f).shape = &shape;
    return f;
}

const char* type_name(const V& v) {
    static const char* const names[] = {"", "tanpa nilai", "kosong", "benar/salah", "angka", "angka", "big", "teks",
                                        "list", "map", "lugut", "multiset", "heap", "bontuk", "karejo"};
    return names[v.kind];
}

// What only a `big` needs. The function `big` fills it in, so that programs
// without one do not carry the arithmetic along.
typedef int (*CompareBig)(const V&, const V&);
typedef V (*CalculateBig)(int op, const V&, const V&, int at);
CompareBig compare_big;
CalculateBig calculate_big;

