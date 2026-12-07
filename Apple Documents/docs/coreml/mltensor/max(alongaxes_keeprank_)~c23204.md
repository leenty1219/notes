---
title: "max(alongAxes:keepRank:)"
path: /documentation/coreml/mltensor/max(alongaxes:keeprank:)
url: https://developer.apple.com/documentation/coreml/mltensor/max(alongaxes:keeprank:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# max(alongAxes:keepRank:)

*Instance Method*

Returns the maximum values along the specified axes.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func max(alongAxes axes: Int..., keepRank: Bool = false) -> MLTensor
```

## Parameters

- `axes`: The axes to reduce.
- `keepRank`: A Boolean indicating whether to keep the reduced axes or not. The default value is `false`.

## Return Value

The reduced tensor.

## Discussion

```swift
let x = MLTensor(shape: [3, 2], scalars: [2, 3, 4, 5, 6, 7], scalarType: Float.self)
let y = x.max(alongAxes: 0, keepRank: true)
y.shape // is [1, 2]
await y.shapedArray(of: Float.self) // is [6.0 7.0]
```

## See Also

### Accessing the minimum, maximum and mean

- [`min(alongAxes:keepRank:)`](min(alongaxes_keeprank_)~405128.md) — Returns the minimum values along the specified axes.
- [`min(keepRank:)`](min(keeprank_)~8927b1.md) — Returns the minimum value in the array.
- [`max(keepRank:)`](max(keeprank_)~e18df9.md) — Returns the maximum value in the array.
- [`mean(alongAxes:keepRank:)`](mean(alongaxes_keeprank_)~46ffce.md) — Returns the mean along the specified axes.
- [`mean(keepRank:)`](mean(keeprank_)~a49247.md) — Returns the mean along all axes.
