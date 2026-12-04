---
title: "textureTarget"
path: /documentation/coreimage/ciimageoption/texturetarget
url: https://developer.apple.com/documentation/coreimage/ciimageoption/texturetarget
kind: property
module: Core Image
platforms: "macOS 10.9+ (deprecated 10.14)"
---

# textureTarget

*Type Property*

The key for an OpenGL texture target.

**Availability:** macOS 10.9+ (deprecated 10.14)

```swift
static let textureTarget: CIImageOption
```

## Discussion

The value for this key must be an [`NSNumber`](../../foundation/nsnumber.md) object containing a supported OpenGL texture target constant, either `GL_TEXTURE_2D` or `GL_TEXTURE_RECTANGLE_ARB`. You may only use this key when initializing an image using the [`init(texture:size:flipped:options:)`](../ciimage/init(texture_size_flipped_options_)~862132.md) method.

## See Also

### Deprecated

- [`init(cgLayer:)`](../ciimage/init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](../ciimage/init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](../ciimage/init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](../ciimage/init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](../ciimage/init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureFormat`](textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
