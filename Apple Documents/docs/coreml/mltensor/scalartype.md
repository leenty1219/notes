---
title: "scalarType"
path: /documentation/coreml/mltensor/scalartype
url: https://developer.apple.com/documentation/coreml/mltensor/scalartype
kind: property
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# scalarType

*Instance Property*

The type of scalars in the tensor.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var scalarType: any MLTensorScalar.Type { get }
```

## See Also

### Accessing tensor properties

- [`isScalar`](isscalar.md) — A Boolean value indicating whether the tensor is a scalar (when the `rank` is equal to `0`) or not.
- [`rank`](rank.md) — The number of dimensions of the tensor.
- [`scalarCount`](scalarcount.md) — The number of scalar elements in the tensor.
- [`shape`](shape.md) — The shape of the tensor.
