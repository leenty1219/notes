---
title: "imageWithData:"
path: /documentation/coreimage/ciimage/imagewithdata:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithdata:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# imageWithData:

*Type Method*

Creates and returns an image object initialized with the supplied image data.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```occ
+ (CIImage *) imageWithData:(NSData *) data;
```

## Parameters

- `data`: The data object that holds the contents of an image file (such as TIFF, GIF, JPG, or whatever else the system supports). The image data must be premultiplied.

## Return Value

An image object initialized with the supplied data, or `nil` if the method cannot create an image representation from the contents of the supplied data object.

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
- [`init(data:)`](init(data_)~bd64cf.md) — Initializes an image object with the supplied image data.
- [`imageWithData:options:`](imagewithdata_options_~a57d7e.md) — Creates and returns an image object initialized with the supplied image data, using the specified options.
