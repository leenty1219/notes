---
title: "CFArrayReleaseCallBack"
path: /documentation/corefoundation/cfarrayreleasecallback
url: https://developer.apple.com/documentation/corefoundation/cfarrayreleasecallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayReleaseCallBack

*Type Alias*

Prototype of a callback function used to release a value before it’s removed from an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFArrayReleaseCallBack = (CFAllocator?, UnsafeRawPointer?) -> Void
```

## Parameters

- `allocator`: The array’s allocator.
- `value`: The value being removed from an array.

## Discussion

This callback is passed to [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) in a [`CFArrayCallBacks`](cfarraycallbacks.md) structure.

## See Also

### Callbacks

- [`CFArrayApplierFunction`](cfarrayapplierfunction.md) — Prototype of a callback function that may be applied to every value in an array.
- [`CFArrayCopyDescriptionCallBack`](cfarraycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value in an array.
- [`CFArrayEqualCallBack`](cfarrayequalcallback.md) — Prototype of a callback function used to determine if two values in an array are equal.
- [`CFArrayRetainCallBack`](cfarrayretaincallback.md) — Prototype of a callback function used to retain a value being added to an array.
