---
title: "writeHEIF10Representation(of:to:colorSpace:options:)"
path: /documentation/coreimage/cicontext/writeheif10representation(of:to:colorspace:options:)
url: https://developer.apple.com/documentation/coreimage/cicontext/writeheif10representation(of:to:colorspace:options:)
kind: method
module: Core Image
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# writeHEIF10Representation(of:to:colorSpace:options:)

*Instance Method*

Renders the image and exports the resulting image data as a file in HEIF10 format.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
func writeHEIF10Representation(of image: CIImage, to url: URL, colorSpace: CGColorSpace, options: [CIImageRepresentationOption : Any] = [:]) throws
```

## Parameters

- `image`: The image object to render.
- `url`: The file URL at which to write the output HEIF file.
- `colorSpace`: The color space in which to render the output image.
- `options`: A dictionary with additional options for export.

## See Also

### Rendering Images for Data or File Export

- [`tiffRepresentation(of:format:colorSpace:options:)`](tiffrepresentation(of_format_colorspace_options_)~122722.md) — Renders the image and exports the resulting image data in TIFF format.
- [`jpegRepresentation(of:colorSpace:options:)`](jpegrepresentation(of_colorspace_options_)~ef13e4.md) — Renders the image and exports the resulting image data in JPEG format.
- [`pngRepresentation(of:format:colorSpace:options:)`](pngrepresentation(of_format_colorspace_options_)~ce96c3.md) — Renders the image and exports the resulting image data in PNG format.
- [`heifRepresentation(of:format:colorSpace:options:)`](heifrepresentation(of_format_colorspace_options_)~152823.md) — Renders the image and exports the resulting image data in HEIF format.
- [`heif10Representation(of:colorSpace:options:)`](heif10representation(of_colorspace_options_)~fc6b27.md) — Renders the image and exports the resulting image data in HEIF10 format.
- [`openEXRRepresentation(of:options:)`](openexrrepresentation(of_options_)~633e00.md) — Renders the image and exports the resulting image data in open EXR format.
- [`writeTIFFRepresentation(of:to:format:colorSpace:options:)`](writetiffrepresentation(of_to_format_colorspace_options_)~6e45f9.md) — Renders the image and exports the resulting image data as a file in TIFF format.
- [`writeJPEGRepresentation(of:to:colorSpace:options:)`](writejpegrepresentation(of_to_colorspace_options_)~085795.md) — Renders the image and exports the resulting image data as a file in JPEG format.
- [`writePNGRepresentation(of:to:format:colorSpace:options:)`](writepngrepresentation(of_to_format_colorspace_options_)~0ce644.md) — Renders the image and exports the resulting image data as a file in PNG format.
- [`writeHEIFRepresentation(of:to:format:colorSpace:options:)`](writeheifrepresentation(of_to_format_colorspace_options_)~87be97.md) — Renders the image and exports the resulting image data as a file in HEIF format.
- [`writeOpenEXRRepresentation(of:to:options:)`](writeopenexrrepresentation(of_to_options_)~1eecc1.md) — Renders the image and exports the resulting image data as a file in open EXR format.
- [`CIImageRepresentationOption`](../ciimagerepresentationoption.md)
