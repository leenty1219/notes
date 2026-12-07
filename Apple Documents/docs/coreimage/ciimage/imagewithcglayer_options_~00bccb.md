---
title: "imageWithCGLayer:options:"
path: /documentation/coreimage/ciimage/imagewithcglayer:options:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithcglayer:options:
kind: method
module: Core Image
platforms: "macOS 10.4+ (deprecated 10.11)"
---

# imageWithCGLayer:options:

*Type Method*

Creates and returns an image object  from the contents supplied by a `CGLayer` object, using the  specified options.

**Availability:** macOS 10.4+ (deprecated 10.11)

```occ
+ (CIImage *) imageWithCGLayer:(CGLayerRef) layer options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `layer`: A `CGLayer` object. For more information see [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066) and [`CGLayer`](../../coregraphics/cglayer.md).
- `options`: A dictionary specifying image options. (See `Image Dictionary Keys`.)

## Return Value

An image object initialized with the contents of the layer object  and set up with the specified options.

## See Also

### Deprecated

- [`imageWithCGLayer:`](imagewithcglayer_~98b827.md) — Creates and returns an image object from the contents supplied by a `CGLayer` object. *(deprecated)*
- [`init(cgLayer:)`](init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`imageWithTexture:size:flipped:colorSpace:`](imagewithtexture_size_flipped_colorspace_~92b13b.md) — Creates and returns an image object initialized with data supplied by an OpenGL texture. *(deprecated)*
- [`imageWithTexture:size:flipped:options:`](imagewithtexture_size_flipped_options_~e72aab.md) — Creates and returns an image object initialized with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`imageWithIOSurface:options:`](imagewithiosurface_options_~72abdb.md) — Creates, using the specified options, and returns an image from the contents of an IOSurface.
- [`init(ioSurface:plane:format:options:)`](init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
