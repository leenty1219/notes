---
title: "CFArrayEqualCallBack"
path: /documentation/corefoundation/cfarrayequalcallback
url: https://developer.apple.com/documentation/corefoundation/cfarrayequalcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayEqualCallBack

*Type Alias*

Prototype of a callback function used to determine if two values in an array are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFArrayEqualCallBack = (UnsafeRawPointer?, UnsafeRawPointer?) -> DarwinBoolean
```

## Parameters

- `value1`: A value in an array to be compared with `value2` for equality.
- `value2`: A value in an array to be compared with `value1` for equality.

## Return Value

`true` if `value1` and `value2` are equal, `false` otherwise.

## Discussion

This callback is passed to [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) in a [`CFArrayCallBacks`](cfarraycallbacks.md) structure.

## See Also

### Callbacks

- [`CFArrayApplierFunction`](cfarrayapplierfunction.md) — Prototype of a callback function that may be applied to every value in an array.
- [`CFArrayCopyDescriptionCallBack`](cfarraycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value in an array.
- [`CFArrayReleaseCallBack`](cfarrayreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from an array.
- [`CFArrayRetainCallBack`](cfarrayretaincallback.md) — Prototype of a callback function used to retain a value being added to an array.
