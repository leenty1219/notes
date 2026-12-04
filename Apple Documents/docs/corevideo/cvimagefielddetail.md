---
title: "CVImageFieldDetail"
path: /documentation/corevideo/cvimagefielddetail
url: https://developer.apple.com/documentation/corevideo/cvimagefielddetail
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageFieldDetail

*Enumeration*

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum CVImageFieldDetail
```

## Topics

### Enumeration Cases

- [`CVImageFieldDetail.spatialFirstLineEarly`](cvimagefielddetail/spatialfirstlineearly.md) — The image buffer contains interleaved fields. The first line of image data corresponds to the first top, odd-numbered, field.
- [`CVImageFieldDetail.spatialFirstLineLate`](cvimagefielddetail/spatialfirstlinelate.md) — The image buffer contains interleaved fields. The first line of image data corresponds to the first bottom, even-numbered, field.
- [`CVImageFieldDetail.temporalBottomFirst`](cvimagefielddetail/temporalbottomfirst.md) — The image buffer contains complete fields in alternating order. The bottom, even-numbered, fields contain image data captured at an earlier time than top, odd-numbered, fields.
- [`CVImageFieldDetail.temporalTopFirst`](cvimagefielddetail/temporaltopfirst.md) — The image buffer contains complete fields in alternating order. The top, odd-numbered, fields contain image data captured at an earlier time than bottom, even-numbered, fields.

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
- [`CVImageYCbCrMatrix`](cvimageycbcrmatrix.md) — Indicates color matrix used for converting image buffer from YCbCr to RGB.
- [`CVImageAlphaChannelMode`](cvimagealphachannelmode.md)
