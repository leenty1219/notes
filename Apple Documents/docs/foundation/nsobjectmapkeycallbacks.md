---
title: "NSObjectMapKeyCallBacks"
path: /documentation/foundation/nsobjectmapkeycallbacks
url: https://developer.apple.com/documentation/foundation/nsobjectmapkeycallbacks
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSObjectMapKeyCallBacks

*Global Variable*

For keys that are objects.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSObjectMapKeyCallBacks: NSMapTableKeyCallBacks
```

## See Also

### Constants

- [`NSIntegerMapKeyCallBacks`](nsintegermapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSIntMapKeyCallBacks`](nsintmapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`). *(deprecated)*
- [`NSNonOwnedPointerMapKeyCallBacks`](nsnonownedpointermapkeycallbacks.md) — For keys that are pointers not freed.
- [`NSNonOwnedPointerOrNullMapKeyCallBacks`](nsnonownedpointerornullmapkeycallbacks.md) — For keys that are pointers not freed, or `NULL`.
- [`NSNonRetainedObjectMapKeyCallBacks`](nsnonretainedobjectmapkeycallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSOwnedPointerMapKeyCallBacks`](nsownedpointermapkeycallbacks.md) — For keys that are pointers, with transfer of ownership upon insertion.
