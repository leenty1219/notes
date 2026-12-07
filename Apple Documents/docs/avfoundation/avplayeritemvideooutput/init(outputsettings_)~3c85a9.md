---
title: "init(outputSettings:)"
path: /documentation/avfoundation/avplayeritemvideooutput/init(outputsettings:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/init(outputsettings:)
kind: init
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# init(outputSettings:)

*Initializer*

Creates a video output object initialized with the specified output settings.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
init(outputSettings: [String : any Sendable]?)
```

## Parameters

- `outputSettings`: The client requirements for output [CVPixelBuffer](../../corevideo/cvpixelbuffer-q2e.md) objects, expressed using the constants in `AVVideoSettings.h`.

## Discussion

For uncompressed video output, start with `kCVPixelBuffer*` keys in `<CoreVideo/CVPixelBuffer.h>`. In addition to the keys in `CVPixelBuffer.h`, uncompressed video settings dictionaries may also provide a value for [`AVVideoAllowWideColorKey`](../avvideoallowwidecolorkey.md).

## See Also

### Creating a video output

- [`init(pixelBufferAttributes:)`](init(pixelbufferattributes_)-7n7v8~4829f5.md) — Creates a video output object using the specified pixel buffer attributes. *(deprecated)*
- [`init(pixelBufferAttributes:)`](init(pixelbufferattributes_)-18izh~db4d12.md) — Initializes an instance of AVPlayerItemVideoOutput, using the specified pixel buffer attributes, for video image output
