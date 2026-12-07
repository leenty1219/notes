---
title: "framebufferOnly"
path: /documentation/quartzcore/cametallayer/framebufferonly
url: https://developer.apple.com/documentation/quartzcore/cametallayer/framebufferonly
kind: property
module: Core Animation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# framebufferOnly

*Instance Property*

A Boolean value that determines whether the layer’s textures are used only for rendering.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var framebufferOnly: Bool { get set }
```

## Discussion

If the value is [`true`](../../swift/true.md) (the default), the [`CAMetalLayer`](../cametallayer.md) class allocates its [`MTLTexture`](../../metal/mtltexture.md) objects with only the [`renderTarget`](../../metal/mtltextureusage/rendertarget.md) usage flag. Core Animation can then optimize the texture for display purposes. However, you may not sample, read from, or write to those textures. To support sampling and pixel read/write operations (at a cost to performance), set this value to [`false`](../../swift/false.md).

## See Also

### Configuring the Layer’s Drawable Objects

- [`pixelFormat`](pixelformat.md) — The pixel format of the layer’s textures.
- [`colorspace`](colorspace.md) — The color space of the rendered content.
- [`drawableSize`](drawablesize.md) — The size, in pixels, of textures for rendering layer content.
