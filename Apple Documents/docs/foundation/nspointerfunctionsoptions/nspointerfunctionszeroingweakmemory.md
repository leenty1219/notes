---
title: "NSPointerFunctionsZeroingWeakMemory"
path: /documentation/foundation/nspointerfunctionsoptions/nspointerfunctionszeroingweakmemory
url: https://developer.apple.com/documentation/foundation/nspointerfunctionsoptions/nspointerfunctionszeroingweakmemory
kind: case
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# NSPointerFunctionsZeroingWeakMemory

*Enumeration Case*

Use weak read and write barriers; use garbage-collected memory on copyIn.

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
NSPointerFunctionsZeroingWeakMemory
```

## Discussion

If you do not use garbage collection, for object personalities, it will hold a non-retained object pointer.

## See Also

### Memory Options

- [`machVirtualMemory`](../nspointerfunctions/options/machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](../nspointerfunctions/options/mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](../nspointerfunctions/options/opaquememory.md) — Take no action when pointers are deleted.
- [`strongMemory`](../nspointerfunctions/options/strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](../nspointerfunctions/options/weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](../nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](../nspointerfunctions/options/strongmemory.md).
- [`NSMapTableWeakMemory`](../nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](../nspointerfunctions/options/weakmemory.md).
- [`NSMapTableZeroingWeakMemory`](../nsmaptablezeroingweakmemory.md) — Equivalent to [`NSPointerFunctionsZeroingWeakMemory`](nspointerfunctionszeroingweakmemory.md). *(deprecated)*
