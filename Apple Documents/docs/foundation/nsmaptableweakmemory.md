---
title: "NSMapTableWeakMemory"
path: /documentation/foundation/nsmaptableweakmemory
url: https://developer.apple.com/documentation/foundation/nsmaptableweakmemory
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMapTableWeakMemory

*Global Variable*

Equivalent to [`weakMemory`](nspointerfunctions/options/weakmemory.md).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSMapTableWeakMemory: NSPointerFunctions.Options { get }
```

## See Also

### Memory Options

- [`machVirtualMemory`](nspointerfunctions/options/machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](nspointerfunctions/options/mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](nspointerfunctions/options/opaquememory.md) — Take no action when pointers are deleted.
- [`strongMemory`](nspointerfunctions/options/strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](nspointerfunctions/options/weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
