---
title: "NSNonRetainedObjectHashCallBacks"
path: /documentation/foundation/nsnonretainedobjecthashcallbacks
url: https://developer.apple.com/documentation/foundation/nsnonretainedobjecthashcallbacks
kind: var
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSNonRetainedObjectHashCallBacks

*Global Variable*

For sets of objects, but without retaining/releasing.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSNonRetainedObjectHashCallBacks: NSHashTableCallBacks
```

## See Also

### Constants

- [`NSIntegerHashCallBacks`](nsintegerhashcallbacks.md) — For sets of `NSInteger`-sized quantities or smaller (for example, `int`, `long`, or `unichar`).
- [`NSNonOwnedPointerHashCallBacks`](nsnonownedpointerhashcallbacks.md) — For sets of pointers, hashed by address.
- [`NSObjectHashCallBacks`](nsobjecthashcallbacks.md) — For sets of objects (similar to `NSSet`).
- [`NSOwnedObjectIdentityHashCallBacks`](nsownedobjectidentityhashcallbacks.md) — For sets of objects, with transfer of ownership upon insertion, using pointer equality.
- [`NSOwnedPointerHashCallBacks`](nsownedpointerhashcallbacks.md) — For sets of pointers, with transfer of ownership upon insertion.
- [`NSPointerToStructHashCallBacks`](nspointertostructhashcallbacks.md) — For sets of pointers to structs, when the first field of the struct is `int`-sized.
