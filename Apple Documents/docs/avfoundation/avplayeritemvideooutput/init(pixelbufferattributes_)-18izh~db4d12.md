---
title: "init(pixelBufferAttributes:)"
path: /documentation/avfoundation/avplayeritemvideooutput/init(pixelbufferattributes:)-18izh
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/init(pixelbufferattributes:)-18izh
kind: init
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# init(pixelBufferAttributes:)

*Initializer*

Initializes an instance of AVPlayerItemVideoOutput, using the specified pixel buffer attributes, for video image output

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
convenience init(pixelBufferAttributes: CVPixelBufferAttributes)
```

## Discussion

- pixelBufferAttributes: The client requirements for output pixel buffers

## See Also

### Creating a video output

- [`init(pixelBufferAttributes:)`](init(pixelbufferattributes_)-7n7v8~4829f5.md) — Creates a video output object using the specified pixel buffer attributes. *(deprecated)*
- [`init(outputSettings:)`](init(outputsettings_)~3c85a9.md) — Creates a video output object initialized with the specified output settings.
