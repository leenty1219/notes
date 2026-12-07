---
title: "NSHashTableWeakMemory"
path: /documentation/foundation/nshashtableweakmemory
url: https://developer.apple.com/documentation/foundation/nshashtableweakmemory
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashTableWeakMemory

*Global Variable*

Equal to [`weakMemory`](nspointerfunctions/options/weakmemory.md). Uses weak read and write barriers appropriate for ARC or GC. Using [`weakMemory`](nspointerfunctions/options/weakmemory.md) object references will turn to `NULL` on last release.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSHashTableWeakMemory: NSPointerFunctions.Options { get }
```

## See Also

### Constants

- [`NSHashTableStrongMemory`](nshashtablestrongmemory.md) — Equal to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
- [`NSHashTableCopyIn`](nshashtablecopyin.md) — Equal to [`copyIn`](nspointerfunctions/options/copyin.md).
- [`NSHashTableObjectPointerPersonality`](nshashtableobjectpointerpersonality.md) — Equal to [`objectPointerPersonality`](nspointerfunctions/options/objectpointerpersonality.md).
