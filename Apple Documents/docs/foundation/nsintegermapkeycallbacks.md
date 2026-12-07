---
title: "NSIntegerMapKeyCallBacks"
path: /documentation/foundation/nsintegermapkeycallbacks
url: https://developer.apple.com/documentation/foundation/nsintegermapkeycallbacks
kind: var
module: Foundation
platforms: "macOS 10.5+"
---

# NSIntegerMapKeyCallBacks

*Global Variable*

For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`).

**Availability:** macOS 10.5+

```swift
let NSIntegerMapKeyCallBacks: NSMapTableKeyCallBacks
```

## See Also

### Constants

- [`NSIntMapKeyCallBacks`](nsintmapkeycallbacks.md) — For keys that are pointer-sized quantities or smaller (for example, `int`, `long`, or `unichar`). *(deprecated)*
- [`NSNonOwnedPointerMapKeyCallBacks`](nsnonownedpointermapkeycallbacks.md) — For keys that are pointers not freed.
- [`NSNonOwnedPointerOrNullMapKeyCallBacks`](nsnonownedpointerornullmapkeycallbacks.md) — For keys that are pointers not freed, or `NULL`.
- [`NSNonRetainedObjectMapKeyCallBacks`](nsnonretainedobjectmapkeycallbacks.md) — For sets of objects, but without retaining/releasing.
- [`NSObjectMapKeyCallBacks`](nsobjectmapkeycallbacks.md) — For keys that are objects.
- [`NSOwnedPointerMapKeyCallBacks`](nsownedpointermapkeycallbacks.md) — For keys that are pointers, with transfer of ownership upon insertion.
