---
title: "CFArrayCopyDescriptionCallBack"
path: /documentation/corefoundation/cfarraycopydescriptioncallback
url: https://developer.apple.com/documentation/corefoundation/cfarraycopydescriptioncallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayCopyDescriptionCallBack

*Type Alias*

Prototype of a callback function used to get a description of a value in an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFArrayCopyDescriptionCallBack = (UnsafeRawPointer?) -> Unmanaged<CFString>?
```

## Parameters

- `value`: The value to be described.

## Return Value

A textual description of `value`. The caller is responsible for releasing this object.

## Discussion

This callback is passed to [`CFArrayCreate(_:_:_:_:)`](cfarraycreate(________)~9ae819.md) in a [`CFArrayCallBacks`](cfarraycallbacks.md) structure. This callback is used by the [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) function.

## See Also

### Callbacks

- [`CFArrayApplierFunction`](cfarrayapplierfunction.md) — Prototype of a callback function that may be applied to every value in an array.
- [`CFArrayEqualCallBack`](cfarrayequalcallback.md) — Prototype of a callback function used to determine if two values in an array are equal.
- [`CFArrayReleaseCallBack`](cfarrayreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from an array.
- [`CFArrayRetainCallBack`](cfarrayretaincallback.md) — Prototype of a callback function used to retain a value being added to an array.
