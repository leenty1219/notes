---
title: "CFBagHashCallBack"
path: /documentation/corefoundation/cfbaghashcallback
url: https://developer.apple.com/documentation/corefoundation/cfbaghashcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBagHashCallBack

*Type Alias*

Prototype of a callback function invoked to compute a hash code for a value. Hash codes are used when values are accessed, added, or removed from a collection.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFBagHashCallBack = (UnsafeRawPointer?) -> CFHashCode
```

## Parameters

- `value`: The value used to compute the hash code.

## Return Value

An integer that can be used as a table address in a hash table structure.

## Discussion

This callback is passed to [`CFBagCreate(_:_:_:_:)`](cfbagcreate(________)~41ac3e.md) in a [`CFBagCallBacks`](cfbagcallbacks.md) structure.

## See Also

### Callbacks

- [`CFBagApplierFunction`](cfbagapplierfunction.md) — Prototype of a callback function that may be applied to every value in a bag.
- [`CFBagCopyDescriptionCallBack`](cfbagcopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value in a bag.
- [`CFBagEqualCallBack`](cfbagequalcallback.md) — Prototype of a callback function used to determine if two values in a bag are equal.
- [`CFBagReleaseCallBack`](cfbagreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from a bag.
- [`CFBagRetainCallBack`](cfbagretaincallback.md) — Prototype of a callback function used to retain a value being added to a bag.
