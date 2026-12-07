---
title: "transposed()"
path: /documentation/coreml/mltensor/transposed()
url: https://developer.apple.com/documentation/coreml/mltensor/transposed()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# transposed()

*Instance Method*

Permutes the tensor with dimensions permuted in reverse order.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func transposed() -> MLTensor
```

## Return Value

A permuted tensor.

## Discussion

For example:

```swift
let x = MLTensor(shape: [1, 2, 3], scalars: [1, 2, 3, 4, 5, 6], scalarType: Float.self)
let y = x.transposed()
y.shape // is [3, 2, 1]
```

## See Also

### Transposing the tensor

- [`transposed(permutation:)`](transposed(permutation_)~148432.md) — Permutes the dimensions of the tensor in the specified order.
