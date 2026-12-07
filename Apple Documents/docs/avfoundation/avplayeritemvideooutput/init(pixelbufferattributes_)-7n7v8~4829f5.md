---
title: "init(pixelBufferAttributes:)"
path: /documentation/avfoundation/avplayeritemvideooutput/init(pixelbufferattributes:)-7n7v8
url: https://developer.apple.com/documentation/avfoundation/avplayeritemvideooutput/init(pixelbufferattributes:)-7n7v8
kind: init
module: AVFoundation
platforms: "iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# init(pixelBufferAttributes:)

*Initializer*

Creates a video output object using the specified pixel buffer attributes.

**Availability:** iOS 6.0+ (deprecated 27.0), iPadOS 6.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.8+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
init(pixelBufferAttributes: [String : any Sendable]? = nil)
```

## Parameters

- `pixelBufferAttributes`: The pixel buffer attributes required for video output. For a list of pixel buffer attributes you can include in this dictionary, see the `CVPixelBuffer.h` header file in the Core Video framework.

## Return Value

An initialized video output object.

## See Also

### Creating a video output

- [`init(pixelBufferAttributes:)`](init(pixelbufferattributes_)-18izh~db4d12.md) — Initializes an instance of AVPlayerItemVideoOutput, using the specified pixel buffer attributes, for video image output
- [`init(outputSettings:)`](init(outputsettings_)~3c85a9.md) — Creates a video output object initialized with the specified output settings.
