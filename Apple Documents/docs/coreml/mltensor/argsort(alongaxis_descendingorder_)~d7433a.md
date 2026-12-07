---
title: "argsort(alongAxis:descendingOrder:)"
path: /documentation/coreml/mltensor/argsort(alongaxis:descendingorder:)
url: https://developer.apple.com/documentation/coreml/mltensor/argsort(alongaxis:descendingorder:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# argsort(alongAxis:descendingOrder:)

*Instance Method*

Returns the indices (or arguments) of a tensor that give its sorted order along the specified axis.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func argsort(alongAxis axis: Int = -1, descendingOrder: Bool = false) -> MLTensor
```

## Parameters

- `axis`: The axis along which to sort. The default is `-1`, which sorts the last axis.
- `descendingOrder`: A Boolean value that determines the sort order. The default is `false` which sorts from largest to least.

## Return Value

A `Int32` tensor of sorted indices.

## Discussion

For example:

```swift
let x = MLTensor([1.0, 3.0, 2.0])
let y = x.argSort()
await y.shapedArray(of: Int32.self) // is [0, 2, 1]
```

## See Also

### Accessing the indicies

- [`argmax()`](argmax().md) — Returns the index of the maximum value of the flattened scalars.
- [`argmax(alongAxis:keepRank:)`](argmax(alongaxis_keeprank_)~4fbd37.md) — Returns the indices of the maximum values along the specified axis.
- [`argmin()`](argmin().md) — Returns the index of the minimum value of the flattened scalars.
- [`argmin(alongAxis:keepRank:)`](argmin(alongaxis_keeprank_)~85758c.md) — Returns the indices of the minimum values along the specified axis.
