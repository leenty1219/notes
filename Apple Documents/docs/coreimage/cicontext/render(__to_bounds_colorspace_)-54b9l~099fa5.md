---
title: "render(_:to:bounds:colorSpace:)"
path: /documentation/coreimage/cicontext/render(_:to:bounds:colorspace:)-54b9l
url: https://developer.apple.com/documentation/coreimage/cicontext/render(_:to:bounds:colorspace:)-54b9l
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+"
---

# render(_:to:bounds:colorSpace:)

*Instance Method*

Renders a region of an image into an IOSurface object.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+

```swift
func render(_ image: CIImage, to surface: IOSurfaceRef, bounds: CGRect, colorSpace: CGColorSpace?)
```

## Parameters

- `image`: A Core Image image object.
- `surface`: The destination IOSurface object.
- `bounds`: The rectangle in the destination IOSurface object to draw into.
- `colorSpace`: The color space of the destination IOSurface object.

## See Also

### Rendering Images

- [`createCGImage(_:from:)`](createcgimage(__from_)~39c198.md) — Creates a Core Graphics image from a region of a Core Image image instance.
- [`createCGImage(_:from:format:colorSpace:)`](createcgimage(__from_format_colorspace_)~c7699e.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling the pixel format and color space of the `CGImage`.
- [`createCGImage(_:from:format:colorSpace:deferred:)`](createcgimage(__from_format_colorspace_deferred_)~b55f38.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling when the image is rendered.
- [`render(_:toBitmap:rowBytes:bounds:format:colorSpace:)`](render(__tobitmap_rowbytes_bounds_format_colorspace_)~101421.md) — Renders to the given bitmap.
- [`render(_:to:)`](render(__to_)~d42def.md) — Renders an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](render(__to_bounds_colorspace_)-2k8l2~d3c221.md) — Renders a region of an image into a pixel buffer.
- [`render(_:to:commandBuffer:bounds:colorSpace:)`](render(__to_commandbuffer_bounds_colorspace_)~e9428a.md) — Renders a region of an image to a Metal texture.
