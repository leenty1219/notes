---
title: "NSHashTableOptions"
path: /documentation/foundation/nshashtableoptions
url: https://developer.apple.com/documentation/foundation/nshashtableoptions
kind: typealias
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSHashTableOptions

*Type Alias*

Components in a bit-field to specify the behavior of elements in an [`NSHashTable`](nshashtable.md) object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
typealias NSHashTableOptions = Int
```

## Topics

### Constants

- [`NSHashTableStrongMemory`](nshashtablestrongmemory.md) — Equal to [`strongMemory`](nspointerfunctions/options/strongmemory.md).
- [`NSHashTableCopyIn`](nshashtablecopyin.md) — Equal to [`copyIn`](nspointerfunctions/options/copyin.md).
- [`NSHashTableObjectPointerPersonality`](nshashtableobjectpointerpersonality.md) — Equal to [`objectPointerPersonality`](nspointerfunctions/options/objectpointerpersonality.md).
- [`NSHashTableWeakMemory`](nshashtableweakmemory.md) — Equal to [`weakMemory`](nspointerfunctions/options/weakmemory.md). Uses weak read and write barriers appropriate for ARC or GC. Using [`weakMemory`](nspointerfunctions/options/weakmemory.md) object references will turn to `NULL` on last ...
