---
title: "CFBagCopyDescriptionCallBack"
path: /documentation/corefoundation/cfbagcopydescriptioncallback
url: https://developer.apple.com/documentation/corefoundation/cfbagcopydescriptioncallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagCopyDescriptionCallBack

*Type Alias*

Prototype of a callback function used to get a description of a value in a bag.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFBagCopyDescriptionCallBack = (UnsafeRawPointer?) -> Unmanaged<CFString>?
```

## Parameters

- `value`: The value to be described.

## Return Value

A textual description of `value`. Ownership follows the [The Create Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-103029).

## Discussion

This callback is passed to [`CFBagCreate(_:_:_:_:)`](cfbagcreate(________)~41ac3e.md) in a [`CFBagCallBacks`](cfbagcallbacks.md) structure. This callback is used by the [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) function.

## See Also

### Callbacks

- [`CFBagApplierFunction`](cfbagapplierfunction.md) — Prototype of a callback function that may be applied to every value in a bag.
- [`CFBagEqualCallBack`](cfbagequalcallback.md) — Prototype of a callback function used to determine if two values in a bag are equal.
- [`CFBagHashCallBack`](cfbaghashcallback.md) — Prototype of a callback function invoked to compute a hash code for a value. Hash codes are used when values are accessed, added, or removed from a collection.
- [`CFBagReleaseCallBack`](cfbagreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from a bag.
- [`CFBagRetainCallBack`](cfbagretaincallback.md) — Prototype of a callback function used to retain a value being added to a bag.
