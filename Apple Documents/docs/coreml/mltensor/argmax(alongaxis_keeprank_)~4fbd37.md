---
title: "argmax(alongAxis:keepRank:)"
path: /documentation/coreml/mltensor/argmax(alongaxis:keeprank:)
url: https://developer.apple.com/documentation/coreml/mltensor/argmax(alongaxis:keeprank:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# argmax(alongAxis:keepRank:)

*Instance Method*

Returns the indices of the maximum values along the specified axis.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func argmax(alongAxis axis: Int, keepRank: Bool = false) -> MLTensor
```

## Parameters

- `axis`: The axis to reduce.
- `keepRank`: A Boolean indicating whether to keep the reduced axis or not. The default value is `false`.

## Return Value

The reduced tensor.

## Discussion

```swift
let x = MLTensor(shape: [3, 2], scalars: [2, 3, 4, 5, 6, 7], scalarType: Float.self)
let y = x.argmax(alongAxis: 0)
y.shape // is [2]
y.scalarType // is Int32
await y.shapedArray(of: Int32.self) // is 2 2
```

## See Also

### Accessing the indicies

- [`argmax()`](argmax().md) — Returns the index of the maximum value of the flattened scalars.
- [`argmin()`](argmin().md) — Returns the index of the minimum value of the flattened scalars.
- [`argmin(alongAxis:keepRank:)`](argmin(alongaxis_keeprank_)~85758c.md) — Returns the indices of the minimum values along the specified axis.
- [`argsort(alongAxis:descendingOrder:)`](argsort(alongaxis_descendingorder_)~d7433a.md) — Returns the indices (or arguments) of a tensor that give its sorted order along the specified axis.
