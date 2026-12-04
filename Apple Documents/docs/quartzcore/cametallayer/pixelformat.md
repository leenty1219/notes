---
title: "pixelFormat"
path: /documentation/quartzcore/cametallayer/pixelformat
url: https://developer.apple.com/documentation/quartzcore/cametallayer/pixelformat
kind: property
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# pixelFormat

*Instance Property*

The pixel format of the layer’s textures.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var pixelFormat: MTLPixelFormat { get set }
```

## Discussion

The default value is [`MTLPixelFormat.bgra8Unorm`](../../metal/mtlpixelformat/bgra8unorm.md).

You must use one of the following formats:

- [`MTLPixelFormat.bgra8Unorm`](../../metal/mtlpixelformat/bgra8unorm.md)
- [`MTLPixelFormat.bgra8Unorm_srgb`](../../metal/mtlpixelformat/bgra8unorm_srgb.md)
- [`MTLPixelFormat.rgba16Float`](../../metal/mtlpixelformat/rgba16float.md)
- [`MTLPixelFormat.rgb10a2Unorm`](../../metal/mtlpixelformat/rgb10a2unorm.md)
- [`MTLPixelFormat.bgr10a2Unorm`](../../metal/mtlpixelformat/bgr10a2unorm.md)
- [`MTLPixelFormat.bgra10_xr`](../../metal/mtlpixelformat/bgra10_xr.md)
- [`MTLPixelFormat.bgra10_xr_srgb`](../../metal/mtlpixelformat/bgra10_xr_srgb.md)
- [`MTLPixelFormat.bgr10_xr`](../../metal/mtlpixelformat/bgr10_xr.md)
- [`MTLPixelFormat.bgr10_xr_srgb`](../../metal/mtlpixelformat/bgr10_xr_srgb.md)

## See Also

### Configuring the Layer’s Drawable Objects

- [`colorspace`](colorspace.md) — The color space of the rendered content.
- [`framebufferOnly`](framebufferonly.md) — A Boolean value that determines whether the layer’s textures are used only for rendering.
- [`drawableSize`](drawablesize.md) — The size, in pixels, of textures for rendering layer content.
