---
title: "CVImageChromaField.SampleLocation"
path: /documentation/corevideo/cvimagechromafield/samplelocation
url: https://developer.apple.com/documentation/corevideo/cvimagechromafield/samplelocation
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageChromaField.SampleLocation

*Enumeration*

Indicates the locations of the chroma sample in the image buffer.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum SampleLocation
```

## Topics

### Enumeration Cases

- [`CVImageChromaField.SampleLocation.bottom`](samplelocation/bottom.md) — Chroma sample is horizontally centered, but is co-sited with the bottom row of luma samples.
- [`CVImageChromaField.SampleLocation.bottomLeft`](samplelocation/bottomleft.md) — Chroma sample is co-sited with the bottom-left luma sample.
- [`CVImageChromaField.SampleLocation.center`](samplelocation/center.md) — Chroma sample is fully centered.
- [`CVImageChromaField.SampleLocation.dv420`](samplelocation/dv420.md) — The Cr and Cb samples are alternatingly co-sited with the left luma samples of the same field.
- [`CVImageChromaField.SampleLocation.left`](samplelocation/left.md) — Chroma sample is horizontally co-sited with the left column of luma samples, but centered vertically.
- [`CVImageChromaField.SampleLocation.top`](samplelocation/top.md) — Chroma sample is horizontally centered, but is co-sited with the top row of luma samples.
- [`CVImageChromaField.SampleLocation.topLeft`](samplelocation/topleft.md) — Chroma sample is co-sited with the top-left luma sample.

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
