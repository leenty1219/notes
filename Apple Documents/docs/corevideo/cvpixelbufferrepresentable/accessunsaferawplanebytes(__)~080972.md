---
title: "accessUnsafeRawPlaneBytes(_:)"
path: /documentation/corevideo/cvpixelbufferrepresentable/accessunsaferawplanebytes(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferrepresentable/accessunsaferawplanebytes(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# accessUnsafeRawPlaneBytes(_:)

*Instance Method*

Access the pixels in the planes contained within this buffer. The base address is locked for reading during the execution of the block.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func accessUnsafeRawPlaneBytes<R>(_ block: ([(properties: CVPixelBufferPlaneProperties, bytes: UnsafeRawBufferPointer)]) throws -> sending R) rethrows -> sending R
```
