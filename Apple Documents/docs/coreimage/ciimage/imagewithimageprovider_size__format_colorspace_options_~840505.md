---
title: "imageWithImageProvider:size::format:colorSpace:options:"
path: /documentation/coreimage/ciimage/imagewithimageprovider:size::format:colorspace:options:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithimageprovider:size::format:colorspace:options:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# imageWithImageProvider:size::format:colorSpace:options:

*Type Method*

Create an image object based on pixels from an image provider object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```occ
+ (CIImage *) imageWithImageProvider:(id) provider size:(size_t) width :(size_t) height format:(CIFormat) format colorSpace:(CGColorSpaceRef) colorSpace options:(NSDictionary<NSString *,id> *) options;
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

 An autoreleased [`CIImage`](../ciimage.md) object based on the data provider.

## Discussion

Core Image retains the provider object until the image is deallocated. The image provider object will not be called until the image is rendered.

## See Also

### Creating an Image

- [`empty()`](empty().md) — Creates and returns an empty image object.
- [`init(image:)`](init(image_)~628fef.md) — Initializes an image object with the specified UIKit image object.
- [`init(image:options:)`](init(image_options_)~55c506.md) — Initializes an image object with the specified UIKit image object, using the specified options.
- [`init(contentsOf:)`](init(contentsof_)~d53f41.md) — Initializes an image object by reading an image from a URL.
- [`imageWithContentsOfURL:`](imagewithcontentsofurl_~979f79.md) — Creates and returns an image object from the contents of a file.
- [`init(contentsOf:options:)`](init(contentsof_options_)~d45eaa.md) — Initializes an image object by reading an image from a URL, using the specified options.
- [`imageWithContentsOfURL:options:`](imagewithcontentsofurl_options_~c8f713.md) — Creates and returns an image object from the contents of a file, using the specified options.
- [`imageWithCGImage:`](imagewithcgimage_~11bfc6.md) — Creates and returns an image object from a Quartz 2D image.
- [`init(cgImage:)`](init(cgimage_)-2kvvb~2fb332.md) — Initializes an image object with a Quartz 2D image.
- [`imageWithCGImage:options:`](imagewithcgimage_options_~bef1e5.md) — Creates and returns an image object from a Quartz 2D image using the specified options.
- [`init(cgImage:options:)`](init(cgimage_options_)-8663h~c6e47a.md) — Initializes an image object with a Quartz 2D image, using the specified options.
- [`imageWithCGImageSource:index:options:`](imagewithcgimagesource_index_options_~cce224.md)
- [`init(cgImageSource:index:options:)`](init(cgimagesource_index_options_)-e2bz~9f046c.md)
- [`imageWithData:`](imagewithdata_~a17d85.md) — Creates and returns an image object initialized with the supplied image data.
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes an image object with the supplied image data.
