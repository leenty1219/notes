---
title: "fillExtendedPixels()"
path: /documentation/corevideo/cvmutablepixelbuffer/fillextendedpixels()
url: https://developer.apple.com/documentation/corevideo/cvmutablepixelbuffer/fillextendedpixels()
kind: method
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# fillExtendedPixels()

*Instance Method*

Fills the extended pixels of the pixel buffer. This method replicates the edge pixels to fill the entire extended region of the image.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@discardableResult mutating func fillExtendedPixels() -> Bool
```

## Discussion

- Returns false if this operation is not supported by the pixel format.
