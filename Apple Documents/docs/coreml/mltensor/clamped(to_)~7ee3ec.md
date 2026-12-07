---
title: "clamped(to:)"
path: /documentation/coreml/mltensor/clamped(to:)
url: https://developer.apple.com/documentation/coreml/mltensor/clamped(to:)
kind: method
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# clamped(to:)

*Instance Method*

Clamps all elements to the given lower and upper bounds, inclusively.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func clamped(to bounds: ClosedRange<Float>) -> MLTensor
```

## Discussion

For example:

```swift
let x = MLTensor([-1.0, 1.0, 2.0])
let y = x.clamped(to: 0...1)
await y.shapedArray(of: Float.self) // is [0.0, 1.0, 1.0]
```

## See Also

### Clamping and concatenating

- [`concatenated(with:alongAxis:)`](concatenated(with_alongaxis_)~a9c943.md) — Returns a concatenated tensor along the specified axis.
