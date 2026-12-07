---
title: "init(pixelBuffer:)"
path: /documentation/coreimage/cirenderdestination/init(pixelbuffer:)
url: https://developer.apple.com/documentation/coreimage/cirenderdestination/init(pixelbuffer:)
kind: init
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# init(pixelBuffer:)

*Initializer*

Creates a render destination based on a Core Video pixel buffer.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
init(pixelBuffer: CVPixelBuffer)
```

## Parameters

- `pixelBuffer`: The [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md) render target.

## Return Value

A [`CIRenderDestination`](../cirenderdestination.md) object for rendering to a [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md).

## Discussion

The destination’s [`colorSpace`](colorspace.md) property will default to a [`CGColorSpace`](../../coregraphics/cgcolorspace.md) created by querying the [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md) object’s attributes.

## See Also

### Creating a Render Destination

- [`init(ioSurface:)`](init(iosurface_)-1hfcq~7175b9.md) — Creates a render destination based on an `IOSurface` object.
- [`init(mtlTexture:commandBuffer:)`](init(mtltexture_commandbuffer_)-2iu5i~b783a2.md) — Creates a render destination based on a Metal texture.
- [`init(width:height:pixelFormat:commandBuffer:mtlTextureProvider:)`](init(width_height_pixelformat_commandbuffer_mtltextureprovider_)~a0fc0f.md) — Creates a render destination based on a Metal texture with specified pixel format.
- [`init(glTexture:target:width:height:)`](init(gltexture_target_width_height_)-9ci8e~42d523.md) — Creates a render destination based on an OpenGL texture.
- [`init(bitmapData:width:height:bytesPerRow:format:)`](init(bitmapdata_width_height_bytesperrow_format_)~536f5c.md) — Creates a render destination based on a client-managed buffer.
