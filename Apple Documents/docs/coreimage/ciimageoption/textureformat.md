---
title: "textureFormat"
path: /documentation/coreimage/ciimageoption/textureformat
url: https://developer.apple.com/documentation/coreimage/ciimageoption/textureformat
kind: property
module: Core Image
platforms: "macOS 10.9+ (deprecated 10.14)"
---

# textureFormat

*Type Property*

The key for an OpenGL texture format.

**Availability:** macOS 10.9+ (deprecated 10.14)

```swift
static let textureFormat: CIImageOption
```

## Discussion

The value for this key must be an [`NSNumber`](../../foundation/nsnumber.md) object containing a Core Image pixel format constant. (See `Pixel Formats`.) You may only use this key when initializing an image using the [`init(texture:size:flipped:options:)`](../ciimage/init(texture_size_flipped_options_)~862132.md) method.

## See Also

### Deprecated

- [`init(cgLayer:)`](../ciimage/init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](../ciimage/init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](../ciimage/init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](../ciimage/init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](../ciimage/init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
