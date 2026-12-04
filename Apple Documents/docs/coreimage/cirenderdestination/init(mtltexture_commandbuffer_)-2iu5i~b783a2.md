---
title: "init(mtlTexture:commandBuffer:)"
path: /documentation/coreimage/cirenderdestination/init(mtltexture:commandbuffer:)-2iu5i
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/init(mtltexture:commandbuffer:)-2iu5i
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(mtlTexture:commandBuffer:)

*Initializer*

Creates a render destination based on a Metal texture.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(mtlTexture texture: any MTLTexture, commandBuffer: (any MTLCommandBuffer)?)
```

## Parameters

- `texture`: The [`MTLTexture`](../../metal/mtltexture.md) object for rendering with [`MTLTextureType`](../../metal/mtltexturetype.md) of [`MTLTextureType.type2D`](../../metal/mtltexturetype/type2d.md).
- `commandBuffer`: An optional [`MTLCommandBuffer`](../../metal/mtlcommandbuffer.md) to use for rendering to the [`MTLTexture`](../../metal/mtltexture.md) destination.

## Return Value

A [`CIRenderDestination`](../cirenderdestination.md) object for rendering to a Metal buffer.

## Discussion

Rendering to a [`MTLTexture`](../../metal/mtltexture.md)-backed [`CIRenderDestination`](../cirenderdestination.md) is supported by only [`MTLTexture`](../../metal/mtltexture.md)-backed [`CIContext`](../cicontext.md) objects.  The texture must have [`MTLTextureType`](../../metal/mtltexturetype.md) of [`MTLTextureType.type2D`](../../metal/mtltexturetype/type2d.md).

The destination’s [`colorSpace`](colorspace.md) property will default to a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) created with [`sRGB`](../../coregraphics/cgcolorspace/srgb.md), [`extendedSRGB`](../../coregraphics/cgcolorspace/extendedsrgb.md), or [`genericGrayGamma2_2`](../../coregraphics/cgcolorspace/genericgraygamma2_2.md).

## See Also

### Creating a Render Destination

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a render destination based on a Core Video pixel buffer.
- [`init(ioSurface:)`](init(iosurface_)-1hfcq~7175b9.md) — Creates a render destination based on an `IOSurface` object.
- [`init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)`](init(width_height_pixelformat_commandbuffer_mtltextureprovider_)~a0fc0f.md) — Creates a render destination based on a Metal texture with specified pixel format.
- [`init(glTexture:target:width:height:)`](init(gltexture_target_width_height_)-9ci8e~42d523.md) — Creates a render destination based on an OpenGL texture.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.
