---
title: "imageWithIOSurface:options:"
path: /documentation/coreimage/ciimage/imagewithiosurface:options:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithiosurface:options:
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+"
---

# imageWithIOSurface:options:

*Type Method*

Creates, using the specified options, and returns an image from the contents of an IOSurface.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+

```occ
+ (CIImage *) imageWithIOSurface:(IOSurfaceRef) surface options:(NSDictionary<NSString *,id> *) options;
```

## Parameters

- `surface`: An IOSurface object.
- `options`: A dictionary specifying image options. (See `Image Dictionary Keys`.)

## Return Value

An image object initialized with the data from the IOSurface.

## See Also

### Related Documentation

- [`imageWithIOSurface:`](imagewithiosurface_~1e5ac0.md) — Creates and returns an image from the contents of an IOSurface.

### Deprecated

- [`imageWithCGLayer:`](imagewithcglayer_~98b827.md) — Creates and returns an image object from the contents supplied by a `CGLayer` object. *(deprecated)*
- [`imageWithCGLayer:options:`](imagewithcglayer_options_~00bccb.md) — Creates and returns an image object  from the contents supplied by a `CGLayer` object, using the  specified options. *(deprecated)*
- [`init(cgLayer:)`](init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`imageWithTexture:size:flipped:colorSpace:`](imagewithtexture_size_flipped_colorspace_~92b13b.md) — Creates and returns an image object initialized with data supplied by an OpenGL texture. *(deprecated)*
- [`imageWithTexture:size:flipped:options:`](imagewithtexture_size_flipped_options_~e72aab.md) — Creates and returns an image object initialized with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
