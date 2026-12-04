---
title: "makeMutablePixelBuffer(_:)"
path: /documentation/corevideo/cvmutablepixelbuffer/pool/makemutablepixelbuffer(_:)
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/pool/makemutablepixelbuffer(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeMutablePixelBuffer(_:)

*Instance Method*

This function creates a new CVMutablePixelBuffer using the pixel buffer attributes specified during pool creation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final func makeMutablePixelBuffer(_ attributes: CVMutablePixelBuffer.Pool.AllocationAttributes = .init()) throws -> CVMutablePixelBuffer
```

## Parameters

- `attributes`: Attributes which control how pixel buffers are allocated

## Discussion

- Returns A new mutable pixel buffer created with creationAttributes passed to [`init(pixelBufferAttributes:configuration:)`](init(pixelbufferattributes_configuration_)~a23a8b.md)
