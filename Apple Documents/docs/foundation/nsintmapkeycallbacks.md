---
title: "NSIntMapKeyCallBacks"
path: /documentation/foundation/nsintmapkeycallbacks
url: https://developer.apple.com/documentation/foundation/nsintmapkeycallbacks
kind: var
module: Foundation
platforms: "iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# NSIntMapKeyCallBacks

*Global Variable*

For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).

**Availability:** iOS 2.0+ (deprecated 2.0), iPadOS 2.0+ (deprecated 2.0), Mac Catalyst 2.0+ (deprecated 2.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
let NSIntMapKeyCallBacks: NSMapTableKeyCallBacks
```

## See Also

### Constants

- [`NSIntegerMapKeyCallBacks`](nsintegermapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSNonOwnedPointerMapKeyCallBacks`](nsnonownedpointermapkeycallbacks.md) — For keys that are pointers not freed.
- [`NSNonOwnedPointerOrNullMapKeyCallBacks`](nsnonownedpointerornullmapkeycallbacks.md) — For keys that are pointers not freed, or `NULL`.
- [`NSNonRetainedObjectMapKeyCallBacks`](nsnonretainedobjectmapkeycallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSObjectMapKeyCallBacks`](nsobjectmapkeycallbacks.md) — For keys that are objects.
- [`NSOwnedPointerMapKeyCallBacks`](nsownedpointermapkeycallbacks.md) — For keys that are pointers, with transfer of ownership upon insertion.
