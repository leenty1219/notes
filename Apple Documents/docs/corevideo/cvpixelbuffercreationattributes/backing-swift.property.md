---
title: "backing"
path: /documentation/corevideo/cvpixelbuffercreationattributes/backing-swift.property
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffercreationattributes/backing-swift.property
kind: property
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# backing

*Instance Property*

Defines how the memory for the pixel buffer backing is allocated. IOSurface backed pixel buffers can be shared between CPU and GPU also across process boundaries. Defaults to `Backing.ioSurface`.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var backing: CVPixelBufferCreationAttributes.Backing
```
