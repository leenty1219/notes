---
title: "pixelBuffer"
path: /documentation/coreml/mlmultiarray/pixelbuffer
url: https://developer.apple.com/documentation/coreml/mlmultiarray/pixelbuffer
kind: property
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# pixelBuffer

*Instance Property*

A reference to the multiarray’s underlying pixel buffer.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 12.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
var pixelBuffer: CVPixelBuffer? { get }
```

## See Also

### Accessing a multiarray’s elements

- [`subscript(_:)`](subscript(__)~a99b68.md)
- [`dataPointer`](datapointer.md) — A pointer to the multiarray’s underlying memory. *(deprecated)*
