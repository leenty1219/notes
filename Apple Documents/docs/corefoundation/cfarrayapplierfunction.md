---
title: "CFArrayApplierFunction"
path: /documentation/corefoundation/cfarrayapplierfunction
url: https://developer.apple.com/documentation/corefoundation/cfarrayapplierfunction
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFArrayApplierFunction

*Type Alias*

Prototype of a callback function that may be applied to every value in an array.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFArrayApplierFunction = (UnsafeRawPointer?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `value`: The current value in an array.
- `context`: The program-defined context parameter given to the applier   function.

## Discussion

This callback is passed to the [`CFArrayApplyFunction(_:_:_:_:)`](cfarrayapplyfunction(________)~e41a6d.md) function, which iterates over the values in an array and applies the behavior defined in the applier function to each value in an array.

## See Also

### Callbacks

- [`CFArrayCopyDescriptionCallBack`](cfarraycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value in an array.
- [`CFArrayEqualCallBack`](cfarrayequalcallback.md) — Prototype of a callback function used to determine if two values in an array are equal.
- [`CFArrayReleaseCallBack`](cfarrayreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from an array.
- [`CFArrayRetainCallBack`](cfarrayretaincallback.md) — Prototype of a callback function used to retain a value being added to an array.
