---
title: "init(cgLayer:)"
path: /documentation/coreimage/ciimage/init(cglayer:)-2lgo6
url: https://developer.apple.com/documentation/coreimage/ciimage/init(cglayer:)-2lgo6
kind: init
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.11)"
---

# init(cgLayer:)

*Initializer*

Initializes an image object  from the contents supplied by a CGLayer object.

**Availability:** macOS 10.4+ (deprecated 10.11)

```swift
init(cgLayer layer: CGLayer)
```

## Parameters

- `layer`: A CGLayer object. For more information see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066) and [`CGLayer`](../../coregraphics/cglayer.md).

## Return Value

The initialized image object.

## See Also

### Deprecated

- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
