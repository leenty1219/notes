---
title: "init(ioSurface:)"
path: /documentation/coreimage/cirenderdestination/init(iosurface:)-1hfcq
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/init(iosurface:)-1hfcq
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(ioSurface:)

*Initializer*

Creates a render destination based on an `IOSurface` object.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(ioSurface surface: IOSurface)
```

## Parameters

- `surface`: The `IOSurface` render target.

## Return Value

A [`CIRenderDestination`](../cirenderdestination.md) object for rendering to an `IOSurface` object.

## Discussion

The destination’s [`colorSpace`](colorspace.md) property will default to a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) created by querying the `IOSurface` object’s attributes.

## See Also

### Creating a Render Destination

- [`init(pixelBuffer:)`](init(pixelbuffer_)~baad67.md) — Creates a render destination based on a Core Video pixel buffer.
- [`init(mtlTexture:commandBuffer:)`](init(mtltexture_commandbuffer_)-2iu5i~b783a2.md) — Creates a render destination based on a Metal texture.
- [`init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)`](init(width_height_pixelformat_commandbuffer_mtltextureprovider_)~a0fc0f.md) — Creates a render destination based on a Metal texture with specified pixel format.
- [`init(glTexture:target:width:height:)`](init(gltexture_target_width_height_)-9ci8e~42d523.md) — Creates a render destination based on an OpenGL texture.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.
