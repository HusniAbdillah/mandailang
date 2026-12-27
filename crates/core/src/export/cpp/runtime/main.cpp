
}  // namespace
}  // namespace mdl

// Deep recursion needs more stack than a program usually gets.
const size_t STACK = size_t(1) << (sizeof(void*) == 8 ? 30 : 28);
#if defined(_WIN32)
extern "C" {
__declspec(dllimport) void* __stdcall CreateThread(void*, size_t, unsigned long(__stdcall*)(void*), void*, unsigned long, unsigned long*);
__declspec(dllimport) unsigned long __stdcall WaitForSingleObject(void*, unsigned long);
}
unsigned long __stdcall start(void*) { mdl::run(); }
int main() {
    std::ios::sync_with_stdio(false);
    _setmode(_fileno(stdout), _O_BINARY);
    const unsigned long reserve_only = 0x10000;
    for (size_t size = STACK; size > 1 << 20; size /= 2)
        if (void* thread = CreateThread(nullptr, size, start, nullptr, reserve_only, nullptr)) WaitForSingleObject(thread, -1);
    mdl::run();
}
#elif defined(__linux__)
int main() {
    std::ios::sync_with_stdio(false);
    static ucontext_t context;
    for (size_t size = STACK; size > 1 << 20; size /= 2) {
        void* stack = mmap(nullptr, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
        if (stack == MAP_FAILED || getcontext(&context)) continue;
        context.uc_stack.ss_sp = stack;
        context.uc_stack.ss_size = size;
        makecontext(&context, mdl::run, 0);
        setcontext(&context);
    }
    mdl::run();
}
#else
void* start(void*) { mdl::run(); }
int main() {
    std::ios::sync_with_stdio(false);
    pthread_attr_t attributes;
    pthread_attr_init(&attributes);
    pthread_t thread;
    for (size_t size = STACK; size > 1 << 20; size /= 2)
        if (!pthread_attr_setstacksize(&attributes, size) && !pthread_create(&thread, &attributes, start, nullptr)) pthread_join(thread, nullptr);
    mdl::run();
}
#endif
