---
title: "replacing(with:where:)"
path: /documentation/coreml/mltensor/replacing(with:where:)
url: https://developer.apple.com/documentation/coreml/mltensor/replacing(with:where:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# replacing(with:where:)

*Instance Method*

Returns a new tensor replacing values from `other` with the corresponding element in `self` where the associated element in `mask` is `true`.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func replacing(with replacement: MLTensor, where mask: MLTensor) -> MLTensor
```

## Parameters

- `replacement`: The replacement values where `mask` is `true`.
- `mask`: The Boolean mask that determines whether the corresponding element / row should be taken from `self` (if the element in `mask` is `false`) or `other` (if `true`).

## Return Value

A new tensor of the same shape and type as `self`.

## Discussion

For example:

```swift
let x = MLTensor([1, 2, 3], scalarType: Float.self)
let y = MLTensor([4, 5, 6], scalarType: Float.self)
let mask = MLTensor([false, true, false])
let z = x.replacing(with: y, where: mask)
await z.shapedArray(of: Float.self) // is [1, 5, 3]
```

## See Also

### Replacing the tensor values

- [`replacing(atIndices:with:alongAxis:)`](replacing(atindices_with_alongaxis_)~100ed4.md) — Replaces slices along the specified indices with the given replacement values.
- [`replacing(with:atIndices:alongAxis:)`](replacing(with_atindices_alongaxis_)~248010.md) — Replaces slices along the specified indices with the given replacement values.
