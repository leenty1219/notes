---
title: "init(cvPixelBuffer:options:)"
path: /documentation/coreimage/ciimage/init(cvpixelbuffer:options:)-9x2pz
url: https://developer.apple.com/documentation/coreimage/ciimage/init(cvpixelbuffer:options:)-9x2pz
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+"
---

# init(cvPixelBuffer:options:)

*Initializer*

Initializes an image object from the contents of a Core Video pixel buffer using the specified options.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+

```swift
init(cvPixelBuffer pixelBuffer: CVPixelBuffer, options: [CIImageOption : Any]? = nil)
```

## Parameters

- `pixelBuffer`: A  `CVPixelBuffer` object.
- `options`: A dictionary that contains options for creating an image object. (See `Image Dictionary Keys`.) The pixel format is supplied by the `CVPixelBuffer` object.

## Return Value

The initialized image object.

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
