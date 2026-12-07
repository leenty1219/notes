---
title: "CVImageChromaField.ChromaSubsampling"
path: /documentation/corevideo/cvimagechromafield/chromasubsampling
url: https://developer.apple.com/documentation/corevideo/cvimagechromafield/chromasubsampling
kind: enum
module: Core Video
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CVImageChromaField.ChromaSubsampling

*Enumeration*

Original format of subsampled data in the image buffer before conversion to 422/2vuy format.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum ChromaSubsampling
```

## Overview

Note: To use these values, ensure that the image buffer data was converted to 4:2:2 format using simple pixel replication.

## Topics

### Enumeration Cases

- [`CVImageChromaField.ChromaSubsampling.4:1:1`](chromasubsampling/4_1_1~de0e0b.md) — The original chroma-subsampled data used 4:1:1 formatting.
- [`CVImageChromaField.ChromaSubsampling.4:2:0`](chromasubsampling/4_2_0~c0ca67.md) — The original chroma-subsampled data used 4:2:0 formatting.
- [`CVImageChromaField.ChromaSubsampling.4:2:2`](chromasubsampling/4_2_2~cb2af1.md) — The original chroma-subsampled data used 4:2:2 formatting.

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
