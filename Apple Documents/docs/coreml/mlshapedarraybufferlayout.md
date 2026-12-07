---
title: "MLShapedArrayBufferLayout"
path: /documentation/coreml/mlshapedarraybufferlayout
url: https://developer.apple.com/documentation/coreml/mlshapedarraybufferlayout
kind: enum
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# MLShapedArrayBufferLayout

*Enumeration*

Buffer layout enum

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
enum MLShapedArrayBufferLayout
```

## Topics

### Buffer layouts

- [`MLShapedArrayBufferLayout.firstMajorContiguous`](mlshapedarraybufferlayout/firstmajorcontiguous.md) — Layout scalars contiguously in first-major order.
- [`MLShapedArrayBufferLayout.lastMajorContiguous`](mlshapedarraybufferlayout/lastmajorcontiguous.md) — Layout scalars contiguously in last-major order.
- [`MLShapedArrayBufferLayout.strides(_:)`](mlshapedarraybufferlayout/strides(__)~9edce1.md) — Layout scalars according to the strides.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Enumerations

- [`MLModelStructure`](mlmodelstructure-swift.enum.md) — An enum representing the structure of a model.
