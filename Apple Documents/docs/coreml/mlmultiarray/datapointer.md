---
title: "dataPointer"
path: /documentation/coreml/mlmultiarray/datapointer
url: https://developer.apple.com/documentation/coreml/mlmultiarray/datapointer
kind: property
module: Core ML
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# dataPointer

*Instance Property*

A pointer to the multiarray’s underlying memory.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
var dataPointer: UnsafeMutableRawPointer { get }
```

## See Also

### Accessing a multiarray’s elements

- [`subscript(_:)`](subscript(__)~a99b68.md)
- [`pixelBuffer`](pixelbuffer.md) — A reference to the multiarray’s underlying pixel buffer.
