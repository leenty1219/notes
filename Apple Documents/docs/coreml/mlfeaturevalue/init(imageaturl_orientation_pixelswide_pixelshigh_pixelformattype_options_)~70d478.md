---
title: "init(imageAtURL:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)"
path: /documentation/coreml/mlfeaturevalue/init(imageaturl:orientation:pixelswide:pixelshigh:pixelformattype:options:)
url: https://developer.apple.com/documentation/coreml/mlfeaturevalue/init(imageaturl:orientation:pixelswide:pixelshigh:pixelformattype:options:)
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(imageAtURL:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)

*Initializer*

Creates a feature value that contains an image defined by an image URL and the image’s orientation, size, and pixel format.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
convenience init(imageAtURL url: URL, orientation: CGImagePropertyOrientation, pixelsWide: Int, pixelsHigh: Int, pixelFormatType: OSType, options: [MLFeatureValue.ImageOption : Any]? = nil) throws
```

## Parameters

- `url`: A [`URL`](../../foundation/url.md) (Swift) or [`NSURL`](../../foundation/nsurl.md) (Objective-C) to an image.
- `orientation`: A [`CGImagePropertyOrientation`](../../imageio/cgimagepropertyorientation.md) instance.
- `pixelsWide`: The image’s width in pixels.
- `pixelsHigh`: The image’s height in pixels.
- `pixelFormatType`: The image’s pixel format (see [Pixel Format Identifiers](../../corevideo/pixel-format-identifiers.md)).
- `options`: A dictionary of [`VNImageCropAndScaleOption`](../../vision/vnimagecropandscaleoption.md) values, each keyed by [`MLFeatureValue.ImageOption`](imageoption.md).

## See Also

### Creating image feature values

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a feature value that contains an image from a pixel buffer.
- [`init(CGImage:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(cgimage_pixelswide_pixelshigh_pixelformattype_options_)-2zg43~1e1c4a.md) — Creates a feature value that contains an image defined by a core graphics image and its size and pixel format.
- [`init(CGImage:orientation:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(cgimage_orientation_pixelswide_pixelshigh_pixelformattype_options_)-4nme0~cb7e97.md) — Creates a feature value that contains an image defined by a core graphics image and its orientation, size, and pixel format.
- [`init(CGImage:constraint:options:)`](init(cgimage_constraint_options_)-1j00l~b616fd.md) — Creates a feature value that contains an image defined by a core graphics image and a constraint.
- [`init(CGImage:orientation:constraint:options:)`](init(cgimage_orientation_constraint_options_)-87vk0~b992a3.md) — Creates a feature value that contains an image defined by a core graphics image, an orientation, and a constraint.
- [`init(imageAtURL:pixelsWide:pixelsHigh:pixelFormatType:options:)`](init(imageaturl_pixelswide_pixelshigh_pixelformattype_options_)~c10a7d.md) — Creates a feature value that contains an image defined by an image URL and the image’s size and pixel format.
- [`init(imageAtURL:constraint:options:)`](init(imageaturl_constraint_options_)~3924ed.md) — Creates a feature value that contains an image defined by an image URL and a constraint.
- [`init(imageAtURL:orientation:constraint:options:)`](init(imageaturl_orientation_constraint_options_)~078300.md) — Creates a feature value that contains an image defined by an image URL, an orientation, and a constraint.
- [`MLImageConstraint`](../mlimageconstraint.md) — The width, height, and pixel format constraints of an image feature.
- [`MLFeatureValue.ImageOption`](imageoption.md) — The initializer options you use to crop and scale an image when creating an image feature value.
