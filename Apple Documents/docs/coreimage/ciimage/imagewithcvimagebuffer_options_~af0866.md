---
title: "imageWithCVImageBuffer:options:"
path: /documentation/coreimage/ciimage/imagewithcvimagebuffer:options:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithcvimagebuffer:options:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# imageWithCVImageBuffer:options:

*Type Method*

Creates and returns an image object from the contents of  `CVImageBuffer` object, using the specified options.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```occ
+ (CIImage *) imageWithCVImageBuffer:(CVImageBufferRef) imageBuffer options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `imageBuffer`: A  `CVImageBuffer` object. For more information, see [`Core Video`](../../corevideo.md).
- `options`: A dictionary specifying image options. (See `Image Dictionary Keys`.)

## Return Value

An image object initialized with the contents of the image buffer object and set up with the specified options.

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
