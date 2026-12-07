---
title: "CIImageRepresentationOption"
path: /documentation/coreimage/ciimagerepresentationoption
url: https://developer.apple.com/documentation/coreimage/ciimagerepresentationoption
kind: struct
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIImageRepresentationOption

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
struct CIImageRepresentationOption
```

## Topics

### Initializers

- [`init(rawValue:)`](ciimagerepresentationoption/init(rawvalue_)~856649.md)

### Type Properties

- [`avDepthData`](ciimagerepresentationoption/avdepthdata.md) — The depth data representation of an image.
- [`avPortraitEffectsMatte`](ciimagerepresentationoption/avportraiteffectsmatte.md)
- [`avSemanticSegmentationMattes`](ciimagerepresentationoption/avsemanticsegmentationmattes.md)
- [`depthImage`](ciimagerepresentationoption/depthimage.md) — `options` dictionary key for image export methods to output depth data.
- [`disparityImage`](ciimagerepresentationoption/disparityimage.md) — `options` dictionary key for image export methods to output disparity data.
- [`portraitEffectsMatteImage`](ciimagerepresentationoption/portraiteffectsmatteimage.md)
- [`semanticSegmentationGlassesMatteImage`](ciimagerepresentationoption/semanticsegmentationglassesmatteimage.md)
- [`semanticSegmentationHairMatteImage`](ciimagerepresentationoption/semanticsegmentationhairmatteimage.md)
- [`semanticSegmentationSkinMatteImage`](ciimagerepresentationoption/semanticsegmentationskinmatteimage.md)
- [`semanticSegmentationSkyMatteImage`](ciimagerepresentationoption/semanticsegmentationskymatteimage.md)
- [`semanticSegmentationTeethMatteImage`](ciimagerepresentationoption/semanticsegmentationteethmatteimage.md)
- [`hdrImage`](ciimagerepresentationoption/hdrimage.md)
- [`hdrGainMapAsRGB`](ciimagerepresentationoption/hdrgainmapasrgb.md) — An optional key and value to request the gain map channel to be color instead of monochrome.
- [`hdrGainMapImage`](ciimagerepresentationoption/hdrgainmapimage.md) — An optional key and value to save a gain map channel to a JPEG or HEIF.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Rendering Images for Data or File Export

- [`tiffRepresentation(of:format:colorSpace:options:)`](cicontext/tiffrepresentation(of_format_colorspace_options_)~122722.md) — Renders the image and exports the resulting image data in TIFF format.
- [`jpegRepresentation(of:colorSpace:options:)`](cicontext/jpegrepresentation(of_colorspace_options_)~ef13e4.md) — Renders the image and exports the resulting image data in JPEG format.
- [`pngRepresentation(of:format:colorSpace:options:)`](cicontext/pngrepresentation(of_format_colorspace_options_)~ce96c3.md) — Renders the image and exports the resulting image data in PNG format.
- [`heifRepresentation(of:format:colorSpace:options:)`](cicontext/heifrepresentation(of_format_colorspace_options_)~152823.md) — Renders the image and exports the resulting image data in HEIF format.
- [`heif10Representation(of:colorSpace:options:)`](cicontext/heif10representation(of_colorspace_options_)~fc6b27.md) — Renders the image and exports the resulting image data in HEIF10 format.
- [`openEXRRepresentation(of:options:)`](cicontext/openexrrepresentation(of_options_)~633e00.md) — Renders the image and exports the resulting image data in open EXR format.
- [`writeTIFFRepresentation(of:to:format:colorSpace:options:)`](cicontext/writetiffrepresentation(of_to_format_colorspace_options_)~6e45f9.md) — Renders the image and exports the resulting image data as a file in TIFF format.
- [`writeJPEGRepresentation(of:to:colorSpace:options:)`](cicontext/writejpegrepresentation(of_to_colorspace_options_)~085795.md) — Renders the image and exports the resulting image data as a file in JPEG format.
- [`writePNGRepresentation(of:to:format:colorSpace:options:)`](cicontext/writepngrepresentation(of_to_format_colorspace_options_)~0ce644.md) — Renders the image and exports the resulting image data as a file in PNG format.
- [`writeHEIFRepresentation(of:to:format:colorSpace:options:)`](cicontext/writeheifrepresentation(of_to_format_colorspace_options_)~87be97.md) — Renders the image and exports the resulting image data as a file in HEIF format.
- [`writeHEIF10Representation(of:to:colorSpace:options:)`](cicontext/writeheif10representation(of_to_colorspace_options_)~99cffd.md) — Renders the image and exports the resulting image data as a file in HEIF10 format.
- [`writeOpenEXRRepresentation(of:to:options:)`](cicontext/writeopenexrrepresentation(of_to_options_)~1eecc1.md) — Renders the image and exports the resulting image data as a file in open EXR format.
