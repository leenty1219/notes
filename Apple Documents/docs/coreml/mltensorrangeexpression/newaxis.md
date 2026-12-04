---
title: "newAxis"
path: /documentation/coreml/mltensorrangeexpression/newaxis
url: https://developer.apple.com/documentation/coreml/mltensorrangeexpression/newaxis
kind: property
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# newAxis

*Type Property*

Expand the tensor at the specified dimension.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static var newAxis: any MLTensorRangeExpression { get }
```

## Discussion

For example:

```swift
let x = MLTensor(randomNormal: [1, 3, 28, 28], scalarType: Float.self)
let y = x[.newAxis, ...]
y.shape // is [1, 1, 3, 28, 28]
```

## See Also

### Expanding and squeezing the tensor

- [`squeezeAxis`](squeezeaxis.md) — Squeeze the tensor at the specified dimension.
- [`fillAll`](fillall.md) — The same as the ellipsis literal `...` used to indicate unspecified dimensions of the tensor.
