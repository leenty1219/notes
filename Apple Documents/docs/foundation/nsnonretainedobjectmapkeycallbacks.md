---
title: "NSNonRetainedObjectMapKeyCallBacks"
path: /documentation/foundation/nsnonretainedobjectmapkeycallbacks
url: https://developer.apple.com/documentation/foundation/nsnonretainedobjectmapkeycallbacks
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSNonRetainedObjectMapKeyCallBacks

*Global Variable*

For sets of objects, but without retaining/releasing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSNonRetainedObjectMapKeyCallBacks: NSMapTableKeyCallBacks
```

## See Also

### Constants

- [`NSIntegerMapKeyCallBacks`](nsintegermapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSIntMapKeyCallBacks`](nsintmapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`). *(deprecated)*
- [`NSNonOwnedPointerMapKeyCallBacks`](nsnonownedpointermapkeycallbacks.md) — For keys that are pointers not freed.
- [`NSNonOwnedPointerOrNullMapKeyCallBacks`](nsnonownedpointerornullmapkeycallbacks.md) — For keys that are pointers not freed, or `NULL`.
- [`NSObjectMapKeyCallBacks`](nsobjectmapkeycallbacks.md) — For keys that are objects.
- [`NSOwnedPointerMapKeyCallBacks`](nsownedpointermapkeycallbacks.md) — For keys that are pointers, with transfer of ownership upon insertion.
