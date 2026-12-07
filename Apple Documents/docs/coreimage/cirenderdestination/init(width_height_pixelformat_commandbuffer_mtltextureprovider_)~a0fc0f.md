---
title: "init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)"
path: /documentation/coreimage/cirenderdestination/init(width:height:pixelformat:commandbuffer:mtltextureprovider:)
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/init(width:height:pixelformat:commandbuffer:mtltextureprovider:)
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)

*Initializer*

Creates a render destination based on a Metal texture with specified pixel format.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(width: Int, height: Int, pixelFormat: MTLPixelFormat, commandBuffer: (any MTLCommandBuffer)?, mtlTextureProvider block: (() -> any MTLTexture)? = nil)
```

## Parameters

- `width`: Width of the [`MTLTexture`](../../metal/mtltexture.md) that will be returned by block.
- `height`: Height of the [`MTLTexture`](../../metal/mtltexture.md) that will be returned by block.
- `pixelFormat`: Pixel format of the [`MTLTexture`](../../metal/mtltexture.md) that will be returned by block.
- `commandBuffer`: An optional [`MTLCommandBuffer`](../../metal/mtlcommandbuffer.md) used for rendering to the [`MTLTexture`](../../metal/mtltexture.md).
- `block`: [`MTLTexture`](../../metal/mtltexture.md)-rendering provider block to be called lazily when the destination is rendered to.  The block must return a texture of [`MTLTextureType`](../../metal/mtltexturetype.md) of [`MTLTextureType.type2D`](../../metal/mtltexturetype/type2d.md).

## Return Value

A [`CIRenderDestination`](../cirenderdestination.md) object for rendering to a Metal texture.

## Discussion

The destination’s [`colorSpace`](colorspace.md) property will default to a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) created with [`sRGB`](../../coregraphics/cgcolorspace/srgb.md), [`extendedSRGB`](../../coregraphics/cgcolorspace/extendedsrgb.md), or [`genericGrayGamma2_2`](../../coregraphics/cgcolorspace/genericgraygamma2_2.md).

## See Also

### Creating a Render Destination

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a render destination based on a Core Video pixel buffer.
- [`init(ioSurface:)`](init(iosurface_)-1hfcq~7175b9.md) — Creates a render destination based on an `IOSurface` object.
- [`init(mtlTexture:commandBuffer:)`](init(mtltexture_commandbuffer_)-2iu5i~b783a2.md) — Creates a render destination based on a Metal texture.
- [`init(glTexture:target:width:height:)`](init(gltexture_target_width_height_)-9ci8e~42d523.md) — Creates a render destination based on an OpenGL texture.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.
