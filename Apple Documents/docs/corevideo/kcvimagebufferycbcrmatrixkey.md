---
title: "kCVImageBufferYCbCrMatrixKey"
path: /documentation/corevideo/kcvimagebufferycbcrmatrixkey
url: https://developer.apple.com/documentation/corevideo/kcvimagebufferycbcrmatrixkey
kind: var
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# kCVImageBufferYCbCrMatrixKey

*Global Variable*

A key to the YCbCr to RGB color conversion matrix for the image buffer.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let kCVImageBufferYCbCrMatrixKey: CFString
```

## Discussion

The color matrix value is of type [`CFString`](../corefoundation/cfstring.md). It indicates the type of conversion matrix Core Video uses when it converts image buffer data from the YCbCr color space to the RGB color space. See [Image Buffer YCbCr Matrix Constants](image-buffer-ycbcr-matrix-constants.md) for more information.

## See Also

### Constants

- [`kCVImageBufferCGColorSpaceKey`](kcvimagebuffercgcolorspacekey.md) — A key to the color space of the image buffer.
- [`kCVImageBufferCleanApertureKey`](kcvimagebuffercleanaperturekey.md) — A key to the dictionary describing the clean aperture for the image buffer.
- [`kCVImageBufferPreferredCleanApertureKey`](kcvimagebufferpreferredcleanaperturekey.md) — A key to the dictionary describing the preferred clean aperture for the image buffer.
- [`kCVImageBufferFieldCountKey`](kcvimagebufferfieldcountkey.md) — A key to the field count for the image buffer.
- [`kCVImageBufferFieldDetailKey`](kcvimagebufferfielddetailkey.md) — A key to the field detail for an image buffer that indicates the order of interlaced video data in the image buffer.
- [`kCVImageBufferPixelAspectRatioKey`](kcvimagebufferpixelaspectratiokey.md) — A key to the dictionary describing the pixel aspect ratio for the image buffer.
- [`kCVImageBufferDisplayDimensionsKey`](kcvimagebufferdisplaydimensionskey.md) — A key to the dictionary describing the display dimensions for the image buffer.
- [`kCVImageBufferGammaLevelKey`](kcvimagebuffergammalevelkey.md) — A key to the gamma level for the image buffer.
- [`kCVImageBufferICCProfileKey`](kcvimagebuffericcprofilekey.md) — A key to the ICC color profile for the image buffer.
- [`kCVImageBufferColorPrimariesKey`](kcvimagebuffercolorprimarieskey.md) — A key to the color primaries gamut for the image buffer.
- [`kCVImageBufferTransferFunctionKey`](kcvimagebuffertransferfunctionkey.md) — A key to the transfer function for the image buffer.
- [`kCVImageBufferChromaLocationTopFieldKey`](kcvimagebufferchromalocationtopfieldkey.md) — A key to the location of chroma top field information in the image buffer.
- [`kCVImageBufferChromaLocationBottomFieldKey`](kcvimagebufferchromalocationbottomfieldkey.md) — A key to the location of chroma bottom field information in the image buffer.
- [`kCVImageBufferChromaSubsamplingKey`](kcvimagebufferchromasubsamplingkey.md) — A key to the original format of subsampled data in the image buffer.
- [`kCVImageBufferAlphaChannelIsOpaque`](kcvimagebufferalphachannelisopaque.md) — A key to indicate whether the alpha channel is fully opaque.
