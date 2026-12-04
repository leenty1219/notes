---
title: "CFSetCopyDescriptionCallBack"
path: /documentation/corefoundation/cfsetcopydescriptioncallback
url: https://developer.apple.com/documentation/corefoundation/cfsetcopydescriptioncallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFSetCopyDescriptionCallBack

*Type Alias*

Prototype of a callback function used to get a description of a value in a set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFSetCopyDescriptionCallBack = (UnsafeRawPointer?) -> Unmanaged<CFString>?
```

## Parameters

- `value`: The value to be described.

## Return Value

A textual description of `value`. The caller is responsible for releasing this object.

## Discussion

This callback is passed to [`CFSetCreate(_:_:_:_:)`](cfsetcreate(________)~5f3d34.md) in a [`CFSetCallBacks`](cfsetcallbacks.md) structure. This callback is used by the [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md) function.

## See Also

### Callbacks

- [`CFSetApplierFunction`](cfsetapplierfunction.md) — Prototype of a callback function that may be applied to every value in a set.
- [`CFSetEqualCallBack`](cfsetequalcallback.md) — Prototype of a callback function used to determine if two values in a set are equal.
- [`CFSetHashCallBack`](cfsethashcallback.md) — Prototype of a callback function called to compute a hash code for a value. Hash codes are used when values are accessed, added, or removed from a collection.
- [`CFSetReleaseCallBack`](cfsetreleasecallback.md) — Prototype of a callback function used to release a value before it’s removed from a set.
- [`CFSetRetainCallBack`](cfsetretaincallback.md) — Prototype of a callback function used to retain a value being added to a set.
