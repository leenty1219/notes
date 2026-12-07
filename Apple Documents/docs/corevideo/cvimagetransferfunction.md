---
title: "CVImageTransferFunction"
path: /documentation/corevideo/cvimagetransferfunction
url: https://developer.apple.com/documentation/corevideo/cvimagetransferfunction
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageTransferFunction

*Enumeration*

The transfer function describes the tonality of an image for use in color matching operations. This value is used along with a color primaries gamut [`CVImageColorPrimaries`](cvimagecolorprimaries.md). Most apps should use the [`CVImageTransferFunction.itu_R_709_2`](cvimagetransferfunction/itu_r_709_2.md) transfer function.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CVImageTransferFunction
```

## Topics

### Enumeration Cases

- [`CVImageTransferFunction.itu_R_2020`](cvimagetransferfunction/itu_r_2020.md) — The transfer function for HDR video specified in ITU-R BT2020 standard.
- [`CVImageTransferFunction.itu_R_2100_HLG`](cvimagetransferfunction/itu_r_2100_hlg.md) — The transfer function for HDR video specified in ITU-R BT2020 HLG standard.
- [`CVImageTransferFunction.itu_R_709_2`](cvimagetransferfunction/itu_r_709_2.md) — The default transfer function for high-definition and standard-definition video.
- [`CVImageTransferFunction.linear`](cvimagetransferfunction/linear.md)
- [`CVImageTransferFunction.sRGB`](cvimagetransferfunction/srgb.md) — The standard transfer function for web and desktop publishing.
- [`CVImageTransferFunction.smpte_240M_1995`](cvimagetransferfunction/smpte_240m_1995.md) — The transfer function for HDTV interim video.
- [`CVImageTransferFunction.smpte_ST_2084_PQ`](cvimagetransferfunction/smpte_st_2084_pq.md) — The transfer function for mapping HDR gamma to absolute light levels.
- [`CVImageTransferFunction.smpte_ST_428_1`](cvimagetransferfunction/smpte_st_428_1.md) — The transfer function for digital cinema distribution master.
- [`CVImageTransferFunction.useGamma`](cvimagetransferfunction/usegamma.md) — The transfer function that’s defined by the gamma level value of the image buffer.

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
- [`CVImageLogTransferFunction`](cvimagelogtransferfunction.md) — Identifies the specific log curve transfer function or gamma of the content.
- [`CVImageYCbCrMatrix`](cvimageycbcrmatrix.md) — Indicates color matrix used for converting image buffer from YCbCr to RGB.
- [`CVImageAlphaChannelMode`](cvimagealphachannelmode.md)
- [`CVImageFieldDetail`](cvimagefielddetail.md)
