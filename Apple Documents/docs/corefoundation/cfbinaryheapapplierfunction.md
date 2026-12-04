---
title: "CFBinaryHeapApplierFunction"
path: /documentation/corefoundation/cfbinaryheapapplierfunction
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapapplierfunction
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFBinaryHeapApplierFunction

*Type Alias*

Callback function used to apply a function to all members of a binary heap.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFBinaryHeapApplierFunction = (UnsafeRawPointer?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `val`: The current value from the binary heap.
- `context`: The program-defined context parameter given to the [`CFBinaryHeapApplyFunction(_:_:_:)`](cfbinaryheapapplyfunction(______)~ab9e7b.md) function.

## See Also

### Callbacks

- [`compare`](cfbinaryheapcallbacks/compare.md) — The callback used to compare values in the binary heap in some operations. This field cannot be `NULL`.
- [`copyDescription`](cfbinaryheapcallbacks/copydescription.md) — Callback function used to get a description of a value in a binary heap.
- [`release`](cfbinaryheapcallbacks/release.md) — Callback function used to release a value before it is removed from a binary heap.
- [`retain`](cfbinaryheapcallbacks/retain.md) — Callback function used to retain a value being added to a binary heap.
- [`version`](cfbinaryheapcallbacks/version.md) — The version number of the structure type being passed in as a parameter to the `CFBinaryHeap` creation functions. This structure is version `0`.
