---
title: "init(cvImageBuffer:options:)"
path: /documentation/coreimage/ciimage/init(cvimagebuffer:options:)-8upim
url: https://developer.apple.com/documentation/coreimage/ciimage/init(cvimagebuffer:options:)-8upim
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(cvImageBuffer:options:)

*Initializer*

Initializes an image object from the contents of a Core Video image buffer, using the specified options.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init(cvImageBuffer imageBuffer: CVImageBuffer, options: [CIImageOption : Any]? = nil)
```

## Parameters

- `imageBuffer`: A  `CVImageBuffer` object in a supported pixel format constant. For more information, see [`Core Video`](../../corevideo.md).
- `options`: A dictionary that contains options for creating an image object. (See `Image Dictionary Keys`.) The pixel format is supplied by the `CVImageBuffer` object.)

## Return Value

The initialized image object.

## Discussion

The `imageBuffer` parameter must be in one of the following formats:

- [`kCVPixelFormatType_32ARGB`](../../corevideo/kcvpixelformattype_32argb.md)
- [`kCVPixelFormatType_422YpCbCr8`](../../corevideo/kcvpixelformattype_422ypcbcr8.md)
- [`kCVPixelFormatType_32BGRA`](../../corevideo/kcvpixelformattype_32bgra.md)

## See Also

### Creating an Image

- [`empty()`](empty().md) — Creates and returns an empty image object.
- [`init(image:)`](init(image_)~628fef.md) — Initializes an image object with the specified UIKit image object.
- [`init(image:options:)`](init(image_options_)~55c506.md) — Initializes an image object with the specified UIKit image object, using the specified options.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes an image object by reading an image from a URL.
- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes an image object by reading an image from a URL, using the specified options.
- [`init(cgImage:)`](init(cgimage_)-2kvvb~2fb332.md) — Initializes an image object with a Quartz 2D image.
- [`init(cgImage:options:)`](init(cgimage_options_)-8663h~c6e47a.md) — Initializes an image object with a Quartz 2D image, using the specified options.
- [`init(cgImageSource:index:options:)`](init(cgimagesource_index_options_)-e2bz~9f046c.md)
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes an image object with the supplied image data.
- [`init(data:options:)`](init(data_options_)~d4c873.md) — Initializes an image object with the supplied image data, using the specified options.
- [`init(bitmapData:bytesPerRow:size:format:colorSpace:)`](init(bitmapdata_bytesperrow_size_format_colorspace_)~ccc9db.md) — Initializes an image object with bitmap data.
- [`init(bitmapImageRep:)`](init(bitmapimagerep_)~a1d888.md) — Initializes an image object with the specified bitmap image representation.
- [`init(imageProvider:size:_:format:colorSpace:options:)`](init(imageprovider_size___format_colorspace_options_)~855b21.md) — Initializes an image object based on pixels from an image provider object.
- [`init(depthData:)`](init(depthdata_)~161e72.md)
- [`init(depthData:options:)`](init(depthdata_options_)~003736.md)
