---
title: "machVirtualMemory"
path: /documentation/foundation/nspointerfunctions/options/machvirtualmemory
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/options/machvirtualmemory
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# machVirtualMemory

*Type Property*

Use Mach memory.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var machVirtualMemory: NSPointerFunctions.Options { get }
```

## See Also

### Memory Options

- [`mallocMemory`](mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](opaquememory.md) — Take no action when pointers are deleted.
- [`strongMemory`](strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](../../nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](strongmemory.md).
- [`NSMapTableWeakMemory`](../../nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](weakmemory.md).
