---
title: "heifRepresentation(of:format:colorSpace:options:)"
path: /documentation/coreimage/cicontext/heifrepresentation(of:format:colorspace:options:)
url: https://developer.apple.com/documentation/coreimage/cicontext/heifrepresentation(of:format:colorspace:options:)
kind: method
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.4+, tvOS 11.0+, visionOS 1.0+"
---

# heifRepresentation(of:format:colorSpace:options:)

*Instance Method*

Renders the image and exports the resulting image data in HEIF format.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.4+, tvOS 11.0+, visionOS 1.0+

```swift
func heifRepresentation(of image: CIImage, format: CIFormat, colorSpace: CGColorSpace, options: [CIImageRepresentationOption : Any] = [:]) -> Data?
```

## Parameters

- `image`: The image object to render.
- `format`: The pixel format for the output image.
- `colorSpace`: The color space in which to render the output image. This color space must conform to either the [`CGColorSpaceModel.rgb`](../../coregraphics/cgcolorspacemodel/rgb.md) or [`CGColorSpaceModel.monochrome`](../../coregraphics/cgcolorspacemodel/monochrome.md) model and must be compatible with the specified pixel format.
- `options`: A dictionary with additional options for export. Supported keys include [`kCGImageDestinationLossyCompressionQuality`](../../imageio/kcgimagedestinationlossycompressionquality.md), [`avDepthData`](../ciimagerepresentationoption/avdepthdata.md), [`depthImage`](../ciimagerepresentationoption/depthimage.md), and [`disparityImage`](../ciimagerepresentationoption/disparityimage.md).

## Return Value

A data representation of the rendered image in HEIF format, or `nil` if the image could not be rendered.

## Discussion

To render an image for export, the image’s contents must not be empty and its [`extent`](../ciimage/extent.md) dimensions must be finite. To export after applying a filter whose output has infinite extent, see the [`clampedToExtent()`](../ciimage/clampedtoextent().md) method.

## See Also

### Rendering Images for Data or File Export

- [`tiffRepresentation(of:format:colorSpace:options:)`](tiffrepresentation(of_format_colorspace_options_)~122722.md) — Renders the image and exports the resulting image data in TIFF format.
- [`jpegRepresentation(of:colorSpace:options:)`](jpegrepresentation(of_colorspace_options_)~ef13e4.md) — Renders the image and exports the resulting image data in JPEG format.
- [`pngRepresentation(of:format:colorSpace:options:)`](pngrepresentation(of_format_colorspace_options_)~ce96c3.md) — Renders the image and exports the resulting image data in PNG format.
- [`heif10Representation(of:colorSpace:options:)`](heif10representation(of_colorspace_options_)~fc6b27.md) — Renders the image and exports the resulting image data in HEIF10 format.
- [`openEXRRepresentation(of:options:)`](openexrrepresentation(of_options_)~633e00.md) — Renders the image and exports the resulting image data in open EXR format.
- [`writeTIFFRepresentation(of:to:format:colorSpace:options:)`](writetiffrepresentation(of_to_format_colorspace_options_)~6e45f9.md) — Renders the image and exports the resulting image data as a file in TIFF format.
- [`writeJPEGRepresentation(of:to:colorSpace:options:)`](writejpegrepresentation(of_to_colorspace_options_)~085795.md) — Renders the image and exports the resulting image data as a file in JPEG format.
- [`writePNGRepresentation(of:to:format:colorSpace:options:)`](writepngrepresentation(of_to_format_colorspace_options_)~0ce644.md) — Renders the image and exports the resulting image data as a file in PNG format.
- [`writeHEIFRepresentation(of:to:format:colorSpace:options:)`](writeheifrepresentation(of_to_format_colorspace_options_)~87be97.md) — Renders the image and exports the resulting image data as a file in HEIF format.
- [`writeHEIF10Representation(of:to:colorSpace:options:)`](writeheif10representation(of_to_colorspace_options_)~99cffd.md) — Renders the image and exports the resulting image data as a file in HEIF10 format.
- [`writeOpenEXRRepresentation(of:to:options:)`](writeopenexrrepresentation(of_to_options_)~1eecc1.md) — Renders the image and exports the resulting image data as a file in open EXR format.
- [`CIImageRepresentationOption`](../ciimagerepresentationoption.md)
