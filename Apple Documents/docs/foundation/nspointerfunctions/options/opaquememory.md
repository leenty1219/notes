---
title: "opaqueMemory"
path: /documentation/foundation/nspointerfunctions/options/opaquememory
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/options/opaquememory
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# opaqueMemory

*Type Property*

Take no action when pointers are deleted.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var opaqueMemory: NSPointerFunctions.Options { get }
```

## Discussion

This is usually the preferred memory option for holding arbitrary pointers.

This is essentially a no-op relinquish function; the acquire function is only used for copy-in operations.  This option is unlikely a to be a good choice for objects.

## See Also

### Memory Options

- [`machVirtualMemory`](machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`strongMemory`](strongmemory.md) — Use strong write-barriers to backing store; use garbage-collected memory on copy-in.
- [`weakMemory`](weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](../../nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](strongmemory.md).
- [`NSMapTableWeakMemory`](../../nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](weakmemory.md).
