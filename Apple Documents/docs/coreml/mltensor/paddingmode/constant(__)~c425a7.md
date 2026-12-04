---
title: "MLTensor.PaddingMode.constant(_:)"
path: /documentation/coreml/mltensor/paddingmode/constant(_:)
url: https://developer.apple.com/documentation/coreml/mltensor/paddingmode/constant(_:)
kind: case
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLTensor.PaddingMode.constant(_:)

*Case*

Pads the input tensor boundaries with a constant value.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
case constant(Float)
```

## See Also

### Padding modes

- [`MLTensor.PaddingMode.reflection`](reflection.md) — Pads the input tensor using the reflection of the input boundary.
- [`MLTensor.PaddingMode.symmetric`](symmetric.md) — Pads the input tensor using the reflection of the input, including the edge value.
