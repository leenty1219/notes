---
title: "strongMemory"
path: /documentation/foundation/nspointerfunctions/options/strongmemory
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/options/strongmemory
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# strongMemory

*Type Property*

Use strong write-barriers to backing store; use garbage-collected memory on copy-in.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var strongMemory: NSPointerFunctions.Options { get }
```

## Discussion

This is the default memory value.

As a special case, if you do not use garbage collection and specify this value in conjunction with [`objectPersonality`](objectpersonality.md) or [`objectPointerPersonality`](objectpointerpersonality.md) then the `NSPointerFunctions` object uses `retain` and `release`.

If you do not use garbage collection, and specify this value in conjunction with a valid non-object personality, it is the same as specifying [`mallocMemory`](mallocmemory.md).

## See Also

### Memory Options

- [`machVirtualMemory`](machvirtualmemory.md) — Use Mach memory.
- [`mallocMemory`](mallocmemory.md) — Use `free()` on removal, `calloc()` on copy in.
- [`opaqueMemory`](opaquememory.md) — Take no action when pointers are deleted.
- [`weakMemory`](weakmemory.md) — Uses weak read and write barriers appropriate for ARC or GC. Using NSPointerFunctionsWeakMemory object references will turn to `NULL` on last release.
- [`NSMapTableStrongMemory`](../../nsmaptablestrongmemory.md) — Equivalent to [`strongMemory`](strongmemory.md).
- [`NSMapTableWeakMemory`](../../nsmaptableweakmemory.md) — Equivalent to [`weakMemory`](weakmemory.md).
