---
title: "imageWithBitmapData:bytesPerRow:size:format:colorSpace:"
path: /documentation/coreimage/ciimage/imagewithbitmapdata:bytesperrow:size:format:colorspace:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithbitmapdata:bytesperrow:size:format:colorspace:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# imageWithBitmapData:bytesPerRow:size:format:colorSpace:

*Type Method*

Creates and returns an image object from bitmap data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (CIImage *) imageWithBitmapData:(NSData *) data bytesPerRow:(size_t) bytesPerRow size:(CGSize) size format:(CIFormat) format colorSpace:(CGColorSpaceRef) colorSpace;
```

## Parameters

- `data`: The bitmap data for the image. This data must be premultiplied.
- `bytesPerRow`: The number of bytes per row.
- `size`: The dimensions of the image.
- `format`: The format and size of each pixel. You must supply a pixel format constant. See `Pixel Formats`.
- `colorSpace`: The color space that the image is defined in. If this value is `nil`, the image is not color matched. Pass `nil` for images that don’t contain color data (such as elevation maps, normal vector maps, and sampled function tables).

## Return Value

An image object.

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
