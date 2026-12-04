---
title: "NSHashTableObjectPointerPersonality"
path: /documentation/foundation/nshashtableobjectpointerpersonality
url: https://developer.apple.com/documentation/foundation/nshashtableobjectpointerpersonality
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashTableObjectPointerPersonality

*Global Variable*

Equal to [`objectPointerPersonality`](nspointerfunctions/options/objectpointerpersonality.md).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSHashTableObjectPointerPersonality: NSPointerFunctions.Options { get }
```

## See Also

### Constants

- [`NSHashTableStrongMemory`](nshashtablestrongmemory.md) — Equal to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
- [`NSHashTableCopyIn`](nshashtablecopyin.md) — Equal to [`copyIn`](nspointerfunctions/options/copyin.md).
- [`NSHashTableWeakMemory`](nshashtableweakmemory.md) — Equal to [`weakMemory`](nspointerfunctions/options/weakmemory.md). Uses weak read and write barriers appropriate for ARC or GC. Using [`weakMemory`](nspointerfunctions/options/weakmemory.md) object references will turn to `NULL` on last ...
