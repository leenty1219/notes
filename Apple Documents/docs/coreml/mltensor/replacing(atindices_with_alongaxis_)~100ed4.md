---
title: "replacing(atIndices:with:alongAxis:)"
path: /documentation/coreml/mltensor/replacing(atindices:with:alongaxis:)
url: https://developer.apple.com/documentation/coreml/mltensor/replacing(atindices:with:alongaxis:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# replacing(atIndices:with:alongAxis:)

*Instance Method*

Replaces slices along the specified indices with the given replacement values.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func replacing(atIndices indices: MLTensor, with replacement: some MLTensorScalar, alongAxis axis: Int) -> MLTensor
```

## Parameters

- `indices`: A 32-bit integer tensor containing indices to scatter values from `replacement`. `indices` must have the same shape as `self` except at `axis`. Must be in the range `[-rank, rank)`.
- `replacement`: The replacement value.
- `axis`: The axis to scatter to.

## Return Value

The updated tensor.

## Discussion

For example:

```swift
let x = MLTensor(shape: [2, 3], scalars: [
    10, 30, 20,
    60, 40, 50
], scalarType: Float.self)
let i = MLTensor(shape: [2, 1], scalars: [
    1,
    0
], scalarType: Int32.self)
let y = x.replacing(with: 99, atIndices: i, alongAxis: 1)
// [[10, 99, 20],
//  [99, 40, 50]]
```

## See Also

### Replacing the tensor values

- [`replacing(with:atIndices:alongAxis:)`](replacing(with_atindices_alongaxis_)~248010.md) — Replaces slices along the specified indices with the given replacement values.
- [`replacing(with:where:)`](replacing(with_where_)~dc4b2f.md) — Returns a new tensor replacing values from `other` with the corresponding element in `self` where the associated element in `mask` is `true`.
