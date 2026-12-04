---
title: "data"
path: /documentation/coregraphics/cgcontext/data
url: https://developer.apple.com/documentation/coregraphics/cgcontext/data
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# data

*Instance Property*

Returns a pointer to the image data associated with a bitmap context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var data: UnsafeMutableRawPointer? { get }
```

## Discussion

If you provided the memory for the bitmap data, you can use this method to get that data pointer. If you passed `NULL` for the data pointer when creating your bitmap context, it is safe to get the data pointer in iOS 4.0 and later and macOS 10.6 and later only. In earlier versions of the operating system, passing `NULL` for the data parameter is not supported and may lead to crashes when attempting to access this data using this function.

## See Also

### Managing a Bitmap Graphics Context

- [`bitmapInfo`](bitmapinfo.md) — Obtains the bitmap information associated with a bitmap graphics context.
- [`alphaInfo`](alphainfo.md) — Returns the alpha information associated with the context, which indicates how a bitmap context handles the alpha component.
- [`bitsPerComponent`](bitspercomponent.md) — Returns the bits per component of a bitmap context.
- [`bitsPerPixel`](bitsperpixel.md) — Returns the bits per pixel of a bitmap context.
- [`bytesPerRow`](bytesperrow.md) — Returns the bytes per row of a bitmap context.
- [`colorSpace`](colorspace.md) — Returns the color space of a bitmap context.
- [`height`](height.md) — Returns the height in pixels of a bitmap context.
- [`width`](width.md) — Returns the width in pixels of a bitmap context.
- [`makeImage()`](makeimage().md) — Creates and returns a CGImage from the pixel data in a bitmap graphics context.
