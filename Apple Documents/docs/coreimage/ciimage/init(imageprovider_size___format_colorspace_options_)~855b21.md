---
title: "init(imageProvider:size:_:format:colorSpace:options:)"
path: /documentation/coreimage/ciimage/init(imageprovider:size:_:format:colorspace:options:)
url: https://developer.apple.com/documentation/coreimage/ciimage/init(imageprovider:size:_:format:colorspace:options:)
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(imageProvider:size:_:format:colorSpace:options:)

*Initializer*

Initializes an image object based on pixels from an image provider object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init(imageProvider provider: Any, size width: Int, _ height: Int, format: CIFormat, colorSpace: CGColorSpace?, options: [CIImageOption : Any]? = nil)
```

## Parameters

- `provider`: An object that implements the `CIImageProvider` protocol.
- `width`: The width of the image.
- `height`: The height of the image.
- `format`: The [`CIFormat`](../ciformat.md) of the provided pixels.
- `colorSpace`: The color space that the image is defined in. If `nil`, then the pixels will not be is not color matched to the Core Image working color space.
- `options`: A dictionary that contains various [`CIImageOption`](../ciimageoption.md) keys that affect the resulting [`CIImage`](../ciimage.md).
The option [`providerTileSize`](../ciimageoption/providertilesize.md) controls if and how the provider object is called in tiles. The option [`providerUserInfo`](../ciimageoption/provideruserinfo.md) allows additional state to be passed to the provider object.

## Return Value

 An initialized [`CIImage`](../ciimage.md) object based on the data provider.

## Discussion

Core Image retains the provider object until the image is deallocated. The image provider object will not be called until the image is rendered.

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
- [`init(depthData:)`](init(depthdata_)~161e72.md)
- [`init(depthData:options:)`](init(depthdata_options_)~003736.md)
- [`init(portaitEffectsMatte:)`](init(portaiteffectsmatte_)~0a0ebe.md)
