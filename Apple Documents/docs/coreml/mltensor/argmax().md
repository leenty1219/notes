---
title: "argmax()"
path: /documentation/coreml/mltensor/argmax()
url: https://developer.apple.com/documentation/coreml/mltensor/argmax()
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# argmax()

*Instance Method*

Returns the index of the maximum value of the flattened scalars.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func argmax() -> MLTensor
```

## Discussion

```swift
let x = MLTensor(shape: [3, 2], scalars: [2, 3, 4, 5, 6, 7], scalarType: Float.self)
let y = x.argmax()
y.shape // is []
y.scalarType // is Int32
await y.shapedArray(of: Int32.self) // is 5
```

## See Also

### Accessing the indicies

- [`argmax(alongAxis:keepRank:)`](argmax(alongaxis_keeprank_)~4fbd37.md) — Returns the indices of the maximum values along the specified axis.
- [`argmin()`](argmin().md) — Returns the index of the minimum value of the flattened scalars.
- [`argmin(alongAxis:keepRank:)`](argmin(alongaxis_keeprank_)~85758c.md) — Returns the indices of the minimum values along the specified axis.
- [`argsort(alongAxis:descendingOrder:)`](argsort(alongaxis_descendingorder_)~d7433a.md) — Returns the indices (or arguments) of a tensor that give its sorted order along the specified axis.
