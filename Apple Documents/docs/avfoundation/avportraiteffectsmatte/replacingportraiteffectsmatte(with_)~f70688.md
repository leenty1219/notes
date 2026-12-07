---
title: "replacingPortraitEffectsMatte(with:)"
path: /documentation/avfoundation/avportraiteffectsmatte/replacingportraiteffectsmatte(with:)
url: https://developer.apple.com/documentation/avfoundation/avportraiteffectsmatte/replacingportraiteffectsmatte(with:)
kind: method
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# replacingPortraitEffectsMatte(with:)

*Instance Method*

Returns a portrait effects matte by wrapping the replacement pixel buffer.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
func replacingPortraitEffectsMatte(with pixelBuffer: CVPixelBuffer) throws -> Self
```

## Parameters

- `pixelBuffer`: A pixel buffer containing a portrait effects matte image, represented as [`kCVPixelFormatType_OneComponent8`](../../corevideo/kcvpixelformattype_onecomponent8.md) with [`kCVImageBufferColorPrimaries_ITU_R_709_2`](../../corevideo/kcvimagebuffercolorprimaries_itu_r_709_2.md) color primaries and a [`kCVImageBufferTransferFunction_Linear`](../../corevideo/kcvimagebuffertransferfunction_linear.md) transfer function.

## See Also

### Creating a Portrait Effects matte

- [Configuring camera capture to collect a Portrait Effects matte](../configuring-camera-capture-to-collect-a-portrait-effects-matte.md) — Prepare your app to capture a portrait effects matte when taking photos.
- [`init(fromDictionaryRepresentation:)`](init(fromdictionaryrepresentation_)~97c2c1.md) — Initializes a portrait effects matte instance from auxiliary image information in an image file.
- [`applyingExifOrientation(_:)`](applyingexiforientation(__)~e64369.md) — Returns a derivative portrait effects matte after applying the specified Exif orientation.
