---
title: "CVProResRawMetadata.RecommendedCrop"
path: /documentation/corevideo/cvproresrawmetadata/recommendedcrop-swift.struct
url: https://developer.apple.com/documentation/corevideo/cvproresrawmetadata/recommendedcrop-swift.struct
kind: struct
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVProResRawMetadata.RecommendedCrop

*Structure*

Recommended pixels to discard in the image after raw conversion.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct RecommendedCrop
```

## Overview

The values may be nonintegral due to downscaling, in which case the handling of fractional parts is implementation-dependent.

## Topics

### Initializers

- [`init(pixelsToDiscardAtStartOfEachRow:pixelsToDiscardAtEndOfEachRow:rowsOfPixelsToDiscardAtTop:rowsOfPixelsToDiscardAtBottom:)`](recommendedcrop-swift.struct/init(pixelstodiscardatstartofeachrow_pixelstodiscardatendofeachrow_rowsofpixelstodiscardattop_rowsofpixelstodiscardatbot~035eb1.md)

### Instance Properties

- [`pixelsToDiscardAtEndOfEachRow`](recommendedcrop-swift.struct/pixelstodiscardatendofeachrow.md) — Pixels to discard from the end (right) of each row of the image.
- [`pixelsToDiscardAtStartOfEachRow`](recommendedcrop-swift.struct/pixelstodiscardatstartofeachrow.md) — Pixels to discard from the start (left) of each row of the image.
- [`rowsOfPixelsToDiscardAtBottom`](recommendedcrop-swift.struct/rowsofpixelstodiscardatbottom.md) — Rows of pixels to discard from the bottom of the image.
- [`rowsOfPixelsToDiscardAtTop`](recommendedcrop-swift.struct/rowsofpixelstodiscardattop.md) — Rows of pixels to discard from the top of the image.

### Type Properties

- [`zero`](recommendedcrop-swift.struct/zero.md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
