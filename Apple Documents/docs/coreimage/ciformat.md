---
title: "CIFormat"
path: /documentation/coreimage/ciformat
url: https://developer.apple.com/documentation/coreimage/ciformat
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFormat

*Structure*

Pixel data formats for image input, output, and processing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIFormat
```

## Topics

### Image Formats

- [`A16`](ciformat/a16.md) — A 16-bit-per-pixel, fixed-point pixel format in which the sole component is alpha.
- [`A8`](ciformat/a8.md) — An 8-bit-per-pixel, fixed-point pixel format in which the sole component is alpha.
- [`ABGR8`](ciformat/abgr8.md) — A 32-bit-per-pixel, fixed-point pixel format in which the alpha value precedes the blue, green, and red color components.
- [`ARGB8`](ciformat/argb8.md) — A 32-bit-per-pixel, fixed-point pixel format in which the alpha value precedes the red, green, and blue color components.
- [`Af`](ciformat/af.md) — A 32-bit-per-pixel, full-width floating-point pixel format in which the sole component is alpha.
- [`Ah`](ciformat/ah.md) — A 16-bit-per-pixel, half-width floating-point pixel format in which the sole component is alpha.
- [`BGRA8`](ciformat/bgra8.md) — A 32-bit-per-pixel, fixed-point pixel format in which the blue, green, and red color components precede the alpha value.
- [`R16`](ciformat/r16.md) — A 16-bit-per-pixel, fixed-point pixel format in which the sole component is a red color value.
- [`R8`](ciformat/r8.md) — An 8-bit-per-pixel, fixed-point pixel format in which the sole component is a red color value.
- [`RG16`](ciformat/rg16.md) — A 32-bit-per-pixel, fixed-point pixel format with only red and green color components.
- [`RG8`](ciformat/rg8.md) — A 16-bit-per-pixel, fixed-point pixel format with only red and green color components.
- [`RGB10`](ciformat/rgb10.md)
- [`RGBA16`](ciformat/rgba16.md) — A 64-bit-per-pixel, fixed-point pixel format.
- [`RGBX16`](ciformat/rgbx16.md)
- [`RGBA8`](ciformat/rgba8.md) — A 32-bit-per-pixel, fixed-point pixel format in which the red, green, and blue color components precede the alpha value.
- [`RGBAf`](ciformat/rgbaf.md) — A 128-bit-per-pixel, floating-point pixel format.
- [`rgbXf`](ciformat/rgbxf.md)
- [`RGBAh`](ciformat/rgbah.md) — A 64-bit-per-pixel, floating-point pixel format.
- [`rgbXh`](ciformat/rgbxh.md)
- [`RGf`](ciformat/rgf.md) — A 64-bit-per-pixel, floating-point pixel format with only red and green color components.
- [`RGh`](ciformat/rgh.md) — A 32-bit-per-pixel, floating-point pixel format with only red and green color components.
- [`Rf`](ciformat/rf.md) — A 32-bit-per-pixel, floating-point pixel format in which the sole component is a red color value.
- [`Rh`](ciformat/rh.md) — A 16-bit-per-pixel, floating-point pixel format in which the sole component is a red color value.
- [`L16`](ciformat/l16.md) — A 16-bit-per-pixel, fixed-point pixel format in which the sole component is luminance.
- [`L8`](ciformat/l8.md) — An 8-bit-per-pixel, fixed-point pixel format in which the sole component is luminance.
- [`LA16`](ciformat/la16.md) — A 32-bit-per-pixel, fixed-point pixel format with only 16-bit luminance and alpha components.
- [`LA8`](ciformat/la8.md) — A 16-bit-per-pixel, fixed-point pixel format with only 8-bit luminance and alpha components.
- [`LAf`](ciformat/laf.md) — A 64-bit-per-pixel, full-width floating-point pixel format with 32-bit luminance and alpha components.
- [`LAh`](ciformat/lah.md) — A 32-bit-per-pixel, half-width floating-point pixel format with 16-bit luminance and alpha components.
- [`Lf`](ciformat/lf.md) — A 32-bit-per-pixel, full-width floating-point pixel format in which the sole component is luminance.
- [`Lh`](ciformat/lh.md) — A 16-bit-per-pixel, half-width floating-point pixel format in which the sole component is luminance.

### Initializers

- [`init(rawValue:)`](ciformat/init(rawvalue_)~856649.md)

### Type Properties

- [`RGBX8`](ciformat/rgbx8.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Custom Filters

- [Writing Custom Kernels](writing-custom-kernels.md) — Write your own custom kernels in either the Core Image Kernel Language or the Metal Shading Language.
- [`CIKernel`](cikernel.md) — A GPU-based image-processing routine used to create custom Core Image filters.
- [`CIColorKernel`](cicolorkernel.md) — A GPU-based image-processing routine that processes only the color information in images, used to create custom Core Image filters.
- [`CIWarpKernel`](ciwarpkernel.md) — A GPU-based image-processing routine that processes only the geometry information in an image, used to create custom Core Image filters.
- [`CIBlendKernel`](ciblendkernel.md) — A GPU-based image-processing routine that is optimized for blending two images.
- [`CISampler`](cisampler.md) — An object that retrieves pixel samples for processing by a filter kernel.
- [`CIFilterShape`](cifiltershape.md) — A description of the bounding shape of a filter and the domain of definition for a filter operation.
