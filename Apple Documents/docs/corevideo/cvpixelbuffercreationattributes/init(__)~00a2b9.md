---
title: "init(_:)"
path: /documentation/corevideo/cvpixelbuffercreationattributes/init(_:)
url: https://developer.apple.com/documentation/corevideo/cvpixelbuffercreationattributes/init(_:)
kind: init
module: Core Video
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# init(_:)

*Initializer*

Convert Attributes to CreationAttributes. This init will fail if [`pixelFormatType`](pixelformattype.md) or [`size`](size.md) properties are absent.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
init?(_ attributes: CVPixelBufferAttributes)
```
