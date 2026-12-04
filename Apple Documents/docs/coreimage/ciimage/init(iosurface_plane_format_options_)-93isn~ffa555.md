---
title: "init(ioSurface:plane:format:options:)"
path: /documentation/coreimage/ciimage/init(iosurface:plane:format:options:)-93isn
url: https://developer.apple.com/documentation/coreimage/ciimage/init(iosurface:plane:format:options:)-93isn
kind: init
module: Core Image
platforms: "macOS 10.9+ (deprecated 10.11)"
---

# init(ioSurface:plane:format:options:)

*Initializer*

Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface.

**Availability:** macOS 10.9+ (deprecated 10.11)

```swift
init(ioSurface surface: IOSurfaceRef, plane: Int, format: CIFormat, options: [CIImageOption : Any]? = nil)
```

## Parameters

- `surface`: An IOSurface object.
- `plane`: The index of the data plane in the IOSurface object containing bitmap data for initializing the image.
- `format`: A pixel format constant. See `Pixel Formats`.
- `options`: A dictionary specifying image options. (See `Image Dictionary Keys`.)

## Return Value

An image object initialized with the data from the IOSurface.

## See Also

### Deprecated

- [`init(cgLayer:)`](init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
