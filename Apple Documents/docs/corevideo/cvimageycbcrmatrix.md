---
title: "CVImageYCbCrMatrix"
path: /documentation/corevideo/cvimageycbcrmatrix
url: https://developer.apple.com/documentation/corevideo/cvimageycbcrmatrix
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageYCbCrMatrix

*Enumeration*

Indicates color matrix used for converting image buffer from YCbCr to RGB.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CVImageYCbCrMatrix
```

## Topics

### Enumeration Cases

- [`CVImageYCbCrMatrix.itu_R_2020`](cvimageycbcrmatrix/itu_r_2020.md) — The conversion matrix for UHDTV digital television images, that follows the ITU Rec 2020 standard.
- [`CVImageYCbCrMatrix.itu_R_601_4`](cvimageycbcrmatrix/itu_r_601_4.md) — The conversion matrix for standard definition television images, that follows the ITU R 601 standard.
- [`CVImageYCbCrMatrix.itu_R_709_2`](cvimageycbcrmatrix/itu_r_709_2.md) — The conversion matrix for HDTV digital television images, that follows the ITU R 709 standard.
- [`CVImageYCbCrMatrix.smpte_240M_1995`](cvimageycbcrmatrix/smpte_240m_1995.md) — The conversion matrix for 1920 x 1135 HDTV images, that follows the SMPTE 240M 1995 standard.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Color and signal characteristics

- [`CVImageColorPrimaries`](cvimagecolorprimaries.md) — Color primaries describe the gamut used for the rendering intent of an image.
- [`CVImageTransferFunction`](cvimagetransferfunction.md) — The transfer function describes the tonality of an image for use in color matching operations. This value is used along with a color primaries gamut [`CVImageColorPrimaries`](cvimagecolorprimaries.md). Most apps should use the [`CVImageT...
- [`CVImageLogTransferFunction`](cvimagelogtransferfunction.md) — Identifies the specific log curve transfer function or gamma of the content.
- [`CVImageAlphaChannelMode`](cvimagealphachannelmode.md)
- [`CVImageFieldDetail`](cvimagefielddetail.md)
