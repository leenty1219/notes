---
title: "NSHashTableStrongMemory"
path: /documentation/foundation/nshashtablestrongmemory
url: https://developer.apple.com/documentation/foundation/nshashtablestrongmemory
kind: var
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashTableStrongMemory

*Global Variable*

Equal to [`strongMemory`](nspointerfunctions/options/strongmemory.md).

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var NSHashTableStrongMemory: NSPointerFunctions.Options { get }
```

## See Also

### Constants

- [`NSHashTableCopyIn`](nshashtablecopyin.md) — Equal to [`copyIn`](nspointerfunctions/options/copyin.md).
- [`NSHashTableObjectPointerPersonality`](nshashtableobjectpointerpersonality.md) — Equal to [`objectPointerPersonality`](nspointerfunctions/options/objectpointerpersonality.md).
- [`NSHashTableWeakMemory`](nshashtableweakmemory.md) — Equal to [`weakMemory`](nspointerfunctions/options/weakmemory.md). Uses weak read and write barriers appropriate for ARC or GC. Using [`weakMemory`](nspointerfunctions/options/weakmemory.md) object references will turn to `NULL` on last ...
