---
title: "imageWithTexture:size:flipped:colorSpace:"
path: /documentation/coreimage/ciimage/imagewithtexture:size:flipped:colorspace:
url: https://developer.apple.com/documentation/coreimage/ciimage/imagewithtexture:size:flipped:colorspace:
kind: method
module: Core Image
platforms: "iOS 6.0+ (deprecated 12.0), iPadOS 6.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0)"
---

# imageWithTexture:size:flipped:colorSpace:

*Type Method*

Creates and returns an image object initialized with data supplied by an OpenGL texture.

**Availability:** iOS 6.0+ (deprecated 12.0), iPadOS 6.0+ (deprecated 12.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.14), tvOS (deprecated 12.0)

```occ
+ (CIImage *) imageWithTexture:(unsigned int) name size:(CGSize) size flipped:(BOOL) flipped colorSpace:(CGColorSpaceRef) colorSpace;
```

## Parameters

- `name`: An OpenGL texture. Because [`CIImage`](../ciimage.md) objects are immutable, the texture  must remain unchanged for the life of the image object. See the discussion for more information.
- `size`: The dimensions of the texture.
- `flipped`: `true` to have Core Image flip the coordinates of the texture vertically to convert between OpenGL and Core Image coordinate systems.
- `colorSpace`: The color space that the image is defined in. If the `colorSpace` value is `nil`, the image is not color matched. Pass `nil` for images that don’t contain color data (such as elevation maps, normal vector maps, and sampled function tables).

## Return Value

An image object initialized with the texture data.

## Discussion

When using a texture to create a [`CIImage`](../ciimage.md) object, the texture must be valid in the Core Image context ([`CIContext`](../cicontext.md)) that you draw the [`CIImage`](../ciimage.md) object into. This means that one of the following must be true:

- The texture must be created using the `CGLContext` object that the Core Image context is based on.
- The context that the texture was created in must be shared with the `CGLContext` that the Core Image context is based on.

Note that textures do not have a retain and release mechanism. This means that your application must make sure that the texture exists for the life cycle of the image. When you no longer need the image, you can delete the texture.

Core Image ignores the texture filtering and wrap modes (`GL_TEXTURE_FILTER` and `GL_TEXTURE_WRAP`) that you set through OpenGL. The filter and wrap modes are overridden by what the [`CISampler`](../cisampler.md) object specifies when you apply a filter to the [`CIImage`](../ciimage.md) object.

## See Also

### Deprecated

- [`imageWithCGLayer:`](imagewithcglayer_~98b827.md) — Creates and returns an image object from the contents supplied by a `CGLayer` object. *(deprecated)*
- [`imageWithCGLayer:options:`](imagewithcglayer_options_~00bccb.md) — Creates and returns an image object  from the contents supplied by a `CGLayer` object, using the  specified options. *(deprecated)*
- [`init(cgLayer:)`](init(cglayer_)-2lgo6~58d0b5.md) — Initializes an image object  from the contents supplied by a CGLayer object. *(deprecated)*
- [`init(cgLayer:options:)`](init(cglayer_options_)-3p3l3~2bef5e.md) — Initializes an image object  from the contents supplied by a CGLayer object, using the  specified options. *(deprecated)*
- [`imageWithTexture:size:flipped:options:`](imagewithtexture_size_flipped_options_~e72aab.md) — Creates and returns an image object initialized with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:colorSpace:)`](init(texture_size_flipped_colorspace_)~fb3223.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`init(texture:size:flipped:options:)`](init(texture_size_flipped_options_)~862132.md) — Initializes an image object with data supplied by an OpenGL texture. *(deprecated)*
- [`imageWithIOSurface:options:`](imagewithiosurface_options_~72abdb.md) — Creates, using the specified options, and returns an image from the contents of an IOSurface.
- [`init(ioSurface:plane:format:options:)`](init(iosurface_plane_format_options_)-93isn~ffa555.md) — Initializes, using the specified format and options, an image with the contents of a specific data plane in an IOSurface. *(deprecated)*
- [`textureTarget`](../ciimageoption/texturetarget.md) — The key for an OpenGL texture target. *(deprecated)*
- [`textureFormat`](../ciimageoption/textureformat.md) — The key for an OpenGL texture format. *(deprecated)*
