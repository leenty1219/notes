---
title: "subscript(_:)"
path: /documentation/coreml/mlshapedarrayprotocol/subscript(_:)-3ao6n
url: https://developer.apple.com/documentation/coreml/mlshapedarrayprotocol/subscript(_:)-3ao6n
kind: subscript
module: Core ML
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# subscript(_:)

*Instance Subscript*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
subscript(_: (UnboundedRange_) -> Void) -> MLShapedArraySlice<Self.Scalar> { get set }
```
