---
title: "NSMapTableZeroingWeakMemory"
path: /documentation/foundation/nsmaptablezeroingweakmemory
url: https://developer.apple.com/documentation/foundation/nsmaptablezeroingweakmemory
kind: var
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# NSMapTableZeroingWeakMemory

*Global Variable*

Equivalent to [`NSPointerFunctionsZeroingWeakMemory`](nspointerfunctionsoptions/nspointerfunctionszeroingweakmemory.md).

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
static const NSPointerFunctionsOptions NSMapTableZeroingWeakMemory;
```

## See Also

### Memory Options

- [`machVirtualMemory`](nspointerfunctions/options/machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](nspointerfunctions/options/mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](nspointerfunctions/options/opaquememory.md) — Take no action when pointers are deleted.
- [`strongMemory`](nspointerfunctions/options/strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](nspointerfunctions/options/weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSPointerFunctionsZeroingWeakMemory`](nspointerfunctionsoptions/nspointerfunctionszeroingweakmemory.md) — Use weak read and write barriers; use garbage-collected memory on copyIn. *(deprecated)*
- [`NSMapTableStrongMemory`](nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
- [`NSMapTableWeakMemory`](nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](nspointerfunctions/options/weakmemory.md).
