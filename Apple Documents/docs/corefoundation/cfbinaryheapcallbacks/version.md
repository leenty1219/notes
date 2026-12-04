---
title: "version"
path: /documentation/corefoundation/cfbinaryheapcallbacks/version
url: https://developer.apple.com/documentation/corefoundation/cfbinaryheapcallbacks/version
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# version

*Instance Property*

The version number of the structure type being passed in as a parameter to the `CFBinaryHeap` creation functions. This structure is version `0`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var version: CFIndex
```

## See Also

### Callbacks

- [`CFBinaryHeapApplierFunction`](../cfbinaryheapapplierfunction.md) — Callback function used to apply a function to all members of a binary heap.
- [`compare`](compare.md) — The callback used to compare values in the binary heap in some operations. This field cannot be `NULL`.
- [`copyDescription`](copydescription.md) — Callback function used to get a description of a value in a binary heap.
- [`release`](release.md) — Callback function used to release a value before it is removed from a binary heap.
- [`retain`](retain.md) — Callback function used to retain a value being added to a binary heap.
