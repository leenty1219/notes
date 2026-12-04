---
title: "alphaInfo"
path: /documentation/coregraphics/cgcontext/alphainfo
url: https://developer.apple.com/documentation/coregraphics/cgcontext/alphainfo
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# alphaInfo

*Instance Property*

Returns the alpha information associated with the context, which indicates how a bitmap context handles the alpha component.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var alphaInfo: CGImageAlphaInfo { get }
```

## Discussion

Every bitmap context contains an attribute that specifies whether the bitmap contains an alpha component, and how it is generated. The alpha component determines the opacity of a pixel when it is drawn.

## See Also

### Managing a Bitmap Graphics Context

- [`bitmapInfo`](bitmapinfo.md) — Obtains the bitmap information associated with a bitmap graphics context.
- [`bitsPerComponent`](bitspercomponent.md) — Returns the bits per component of a bitmap context.
- [`bitsPerPixel`](bitsperpixel.md) — Returns the bits per pixel of a bitmap context.
- [`bytesPerRow`](bytesperrow.md) — Returns the bytes per row of a bitmap context.
- [`colorSpace`](colorspace.md) — Returns the color space of a bitmap context.
- [`data`](data.md) — Returns a pointer to the image data associated with a bitmap context.
- [`height`](height.md) — Returns the height in pixels of a bitmap context.
- [`width`](width.md) — Returns the width in pixels of a bitmap context.
- [`makeImage()`](makeimage().md) — Creates and returns a CGImage from the pixel data in a bitmap graphics context.
