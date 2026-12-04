---
title: "init(glTexture:target:width:height:)"
path: /documentation/coreimage/cirenderdestination/init(gltexture:target:width:height:)-9ci8e
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/init(gltexture:target:width:height:)-9ci8e
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(glTexture:target:width:height:)

*Initializer*

Creates a render destination based on an OpenGL texture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(glTexture texture: UInt32, target: UInt32, width: Int, height: Int)
```

## Parameters

- `texture`: `GLTexture`-backed texture data.
- `target`: A value denoting the type of destination.  Use `GL_TEXTURE_2D` if your texture dimensions are a power of two, or `GL_TEXTURE_RECTANGLE_EXT` otherwise.
- `width`: Width of the texture in texels.
- `height`: Height of the texture in texels.

## Return Value

A [`CIRenderDestination`](../cirenderdestination.md) object for rendering to a `GLTexture` supported by `GLContext`-backed [`CIContext`](../cicontext.md).

## Discussion

Rendering to a `GLTexture`-backed [`CIRenderDestination`](../cirenderdestination.md) is supported by only `GLContext`-backed [`CIContext`](../cicontext.md).

The destination’s [`colorSpace`](colorspace.md) property will default to a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) created with [`sRGB`](../../coregraphics/cgcolorspace/srgb.md), [`extendedSRGB`](../../coregraphics/cgcolorspace/extendedsrgb.md), or [`genericGrayGamma2_2`](../../coregraphics/cgcolorspace/genericgraygamma2_2.md).

## See Also

### Creating a Render Destination

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a render destination based on a Core Video pixel buffer.
- [`init(ioSurface:)`](init(iosurface_)-1hfcq~7175b9.md) — Creates a render destination based on an `IOSurface` object.
- [`init(mtlTexture:commandBuffer:)`](init(mtltexture_commandbuffer_)-2iu5i~b783a2.md) — Creates a render destination based on a Metal texture.
- [`init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)`](init(width_height_pixelformat_commandbuffer_mtltextureprovider_)~a0fc0f.md) — Creates a render destination based on a Metal texture with specified pixel format.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.
