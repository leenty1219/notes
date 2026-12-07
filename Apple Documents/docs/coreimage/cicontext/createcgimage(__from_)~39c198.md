---
title: "createCGImage(_:from:)"
path: /documentation/coreimage/cicontext/createcgimage(_:from:)
url: https://developer.apple.com/documentation/coreimage/cicontext/createcgimage(_:from:)
kind: method
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# createCGImage(_:from:)

*Instance Method*

Creates a Core Graphics image from a region of a Core Image image instance.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func createCGImage(_ image: CIImage, from fromRect: CGRect) -> CGImage?
```

## Parameters

- `image`: A [`CIImage`](../ciimage.md) image instance for which to create a `CGImage`.
- `fromRect`: The `CGRect` region of the `image` to use. This region relative to the cartesean coordinate system of `image`. This region will be intersected with integralized and intersected with `image.extent`.

## Return Value

 Returns a new `CGImage` instance. You are responsible for releasing the returned image when you no longer need it. The returned value will be `null` if the extent is empty or too big.

## Discussion

The color space of the created `CGImage` will be sRGB unless the receiving [`CIContext`](../cicontext.md) was created with a `kCIContextOutputColorSpace` option.

Normally the pixel format of the created CGImage will be 8 bits-per-component. It will be 16 bits-per-component float if the above color space is HDR.

## See Also

### Rendering Images

- [`createCGImage(_:from:format:colorSpace:)`](createcgimage(__from_format_colorspace_)~c7699e.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling the pixel format and color space of the `CGImage`.
- [`createCGImage(_:from:format:colorSpace:deferred:)`](createcgimage(__from_format_colorspace_deferred_)~b55f38.md) — Creates a Core Graphics image from a region of a Core Image image instance with an option for controlling when the image is rendered.
- [`render(_:toBitmap:rowBytes:bounds:format:colorSpace:)`](render(__tobitmap_rowbytes_bounds_format_colorspace_)~101421.md) — Renders to the given bitmap.
- [`render(_:to:)`](render(__to_)~d42def.md) — Renders an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](render(__to_bounds_colorspace_)-2k8l2~d3c221.md) — Renders a region of an image into a pixel buffer.
- [`render(_:to:bounds:colorSpace:)`](render(__to_bounds_colorspace_)-54b9l~099fa5.md) — Renders a region of an image into an IOSurface object.
- [`render(_:to:commandBuffer:bounds:colorSpace:)`](render(__to_commandbuffer_bounds_colorspace_)~e9428a.md) — Renders a region of an image to a Metal texture.
