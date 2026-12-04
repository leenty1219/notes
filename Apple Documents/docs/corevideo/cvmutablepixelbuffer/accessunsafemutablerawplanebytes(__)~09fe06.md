---
title: "accessUnsafeMutableRawPlaneBytes(_:)"
path: /documentation/corevideo/cvmutablepixelbuffer/accessunsafemutablerawplanebytes(_:)
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/accessunsafemutablerawplanebytes(_:)
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# accessUnsafeMutableRawPlaneBytes(_:)

*Instance Method*

Access the pixels in the planes contained within this buffer. The base address is locked for writing during the execution of the block.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
mutating func accessUnsafeMutableRawPlaneBytes<R>(_ block: ([(properties: CVPixelBufferPlaneProperties, bytes: UnsafeMutableRawBufferPointer)]) throws -> sending R) rethrows -> sending R
```
