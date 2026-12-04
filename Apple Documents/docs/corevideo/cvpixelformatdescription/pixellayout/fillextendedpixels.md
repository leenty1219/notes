---
title: "fillExtendedPixels"
path: /documentation/corevideo/cvpixelformatdescription/pixellayout/fillextendedpixels
url: https://developer.apple.com/documentation/corevideo/cvpixelformatdescription/pixellayout/fillextendedpixels
kind: property
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# fillExtendedPixels

*Instance Property*

Callback which can replicate edge pixels to the extended pixels.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var fillExtendedPixels: (@Sendable (inout CVMutablePixelBuffer) -> Void)?
```
