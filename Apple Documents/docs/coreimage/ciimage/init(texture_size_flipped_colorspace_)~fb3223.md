---
title: "init(texture:size:flipped:colorSpace:)"
path: /documentation/coreimage/ciimage/init(texture:size:flipped:colorspace:)
url: https://developer.apple.com/documentation/coreimage/ciimage/init(texture:size:flipped:colorspace:)
kind: init
module: Core Image
platforms: "iOS 6.0+ (deprecated 12.0), iPadOS 6.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0)"
---

# init(texture:size:flipped:colorSpace:)

*Initializer*

Initializes an image object with data supplied by an OpenGL texture.

**Availability:** iOS 6.0+ (deprecated 12.0), iPadOS 6.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0)

```swift
init(texture name: UInt32, size: CGSize, flipped: Bool, colorSpace: CGColorSpace?)
```

## Parameters

- `name`: An OpenGL texture. Because [`CIImage`](../ciimage.md) objects are immutable, the texture  must remain unchanged for the life of the image object. See the discussion for more information.
- `size`: The dimensions of the texture.
- `flipped`: `true` to have Core Image flip the coordinates of the texture vertically to convert between OpenGL and Core Image coordinate systems.
- `colorSpace`: The color space that the image is defined in. This must be a Quartz color space ([`CGColorSpace`](../../coregraphics/cgcolorspace.md)). If the `colorSpace` value is `nil`, the image is not color matched. Pass `nil` for images that don’t contain color data (such as elevation maps, normal vector maps, and sampled function tables).

## Return Value

The initialized image object.

## Discussion

When you use a texture to create a [`CIImage`](../ciimage.md) object, the texture must be valid in the Core Image context ([`CIContext`](../cicontext.md)) that you draw the [`CIImage`](../ciimage.md) object into. This means that one of the following must be true:

- The texture must be created using the `CGLContext` object that the [`CIContext`](../cicontext.md) is based on.
- The context that the texture was created in must be shared with the `CGLContext` that the [`CIContext`](../cicontext.md)is based on.

Note that textures do not have a retain and release mechanism. This means that your application must make sure that the texture exists for the life cycle of the image. When you no longer need the image, you can delete the texture.

Core Image ignores the texture filtering and wrap modes (`GL_TEXTURE_FILTER` and `GL_TEXTURE_WRAP`) that you set through OpenGL. The filter and wrap modes are overridden by what the CISampler object specifies when you apply a filter to the [`CIImage`](../ciimage.md) object.

## See Also

### Deprecated

- [`init(cgLayer:)`](init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(ioSurface:plane:format:options:)`](init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
