---
title: "shape"
path: /documentation/coreml/mlmultiarray/shape
url: https://developer.apple.com/documentation/coreml/mlmultiarray/shape
kind: property
module: Core ML
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# shape

*Instance Property*

The multiarray’s multidimensional shape as a number array in which each element’s value is the size of the corresponding dimension.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var shape: [NSNumber] { get }
```

## See Also

### Inspecting a multiarray

- [`count`](count.md) — The total number of elements in the multiarray.
- [`dataType`](datatype.md) — The underlying type of the multiarray.
- [`strides`](strides.md) — A number array in which each element is the number of memory locations that span the length of the corresponding dimension.
