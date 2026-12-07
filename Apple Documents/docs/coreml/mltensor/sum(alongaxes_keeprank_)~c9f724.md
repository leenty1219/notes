---
title: "sum(alongAxes:keepRank:)"
path: /documentation/coreml/mltensor/sum(alongaxes:keeprank:)
url: https://developer.apple.com/documentation/coreml/mltensor/sum(alongaxes:keeprank:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# sum(alongAxes:keepRank:)

*Instance Method*

Returns the sum along the specified axes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func sum(alongAxes axes: Int..., keepRank: Bool = false) -> MLTensor
```

## Parameters

- `axes`: The axes to reduce.
- `keepRank`: A Boolean indicating whether to keep the reduced axes or not. The default value is `false`.

## Return Value

The reduced tensor.

## Discussion

For example:

```swift
let x = MLTensor(shape: [3, 2], scalars: [2, 3, 4, 5, 6, 7], scalarType: Float.self)
let y = x.sum(alongAxes: 0, keepRank: true)
y.shape // is [1, 2]
await y.shapedArray(of: Float.self) // is [[12, 15]]
```

## See Also

### Getting the sum

- [`sum(keepRank:)`](sum(keeprank_)~5dc149.md) — Returns the sum along all axes.
