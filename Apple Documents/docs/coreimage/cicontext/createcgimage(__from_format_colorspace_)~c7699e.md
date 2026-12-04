---
title: "createCGImage(_:from:format:colorSpace:)"
path: /documentation/coreimage/cicontext/createcgimage(_:from:format:colorspace:)
url: https://developer.apple.com/documentation/coreimage/cicontext/createcgimage(_:from:format:colorspace:)
kind: method
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# createCGImage(_:from:format:colorSpace:)

*Instance Method*

Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling the pixel format and color space of the `CGImage`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func createCGImage(_ image: CIImage, from fromRect: CGRect, format: CIFormat, colorSpace: CGColorSpace?) -> CGImage?
```

## Parameters

- `image`: A [`CIImage`](../ciimage.md) image instance for which to create a `CGImage`.
- `fromRect`: The `CGRect` region of the `image` to use. This region relative to the cartesean coordinate system of `image`. This region will be intersected with integralized and intersected with `image.extent`.
- `format`: A [`CIFormat`](../ciformat.md) to specify the pixel format of the created `CGImage`. For example, if `kCIFormatRGBX16` is specified, then the created `CGImage` will be 16 bits-per-component and opaque.
- `colorSpace`: The `CGColorSpace` for the output image. This color space must have either `CGColorSpaceModel.rgb` or `CGColorSpaceModel.monochrome` and be compatible with the specified pixel format.

## Return Value

 Returns a new `CGImage` instance. You are responsible for releasing the returned image when you no longer need it. The returned value will be `null` if the extent is empty or too big.

## See Also

### Rendering Images

- [`createCGImage(_:from:)`](createcgimage(__from_)~39c198.md) — Creates a Core Graphics image from a region of a Core Image image instance.
- [`createCGImage(_:from:format:colorSpace:deferred:)`](createcgimage(__from_format_colorspace_deferred_)~b55f38.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling when the image is rendered.
- [`render(_:toBitmap:rowBytes:bounds:format:colorSpace:)`](render(__tobitmap_rowbytes_bounds_format_colorspace_)~101421.md) — Renders to the given bitmap.
- [`render(_:to:)`](render(__to_)~d42def.md) — Renders an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](render(__to_bounds_colorspace_)-2k8l2~d3c221.md) — Renders a region of an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](render(__to_bounds_colorspace_)-54b9l~099fa5.md) — Renders a region of an image into an IOSurface object.
- [`render(_:to:commandBuffer:bounds:colorSpace:)`](render(__to_commandbuffer_bounds_colorspace_)~e9428a.md) — Renders a region of an image to a Metal texture.
