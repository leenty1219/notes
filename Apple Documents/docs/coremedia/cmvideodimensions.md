---
title: "CMVideoDimensions"
path: /documentation/coremedia/cmvideodimensions
url: https://developer.apple.com/documentation/coremedia/cmvideodimensions
kind: struct
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMVideoDimensions

*Structure*

A structure that represents video dimensions.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CMVideoDimensions
```

## Overview

The units are pixels.

## Topics

### Creating Video Dimensions

- [`init()`](cmvideodimensions/init().md)
- [`init(width:height:)`](cmvideodimensions/init(width_height_)~e574d3.md)

### Inspecting Video Dimensions

- [`height`](cmvideodimensions/height.md) — The height of the video.
- [`width`](cmvideodimensions/width.md) — The width of the video.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Data Types

- [`CMAudioFormatDescriptionMask`](cmaudioformatdescriptionmask.md) — A type for mask bits that represent parts of an audio format description.
- [`CMMediaType`](cmmediatype.md) — Constants that represent media types.
- [`CMAudioCodecType`](cmaudiocodectype.md) — An audio codec type.
- [`CMVideoCodecType`](cmvideocodectype.md) — A video codec type.
- [`CMTextDisplayFlags`](cmtextdisplayflags.md) — An integer value that describes the display mode flags for text media.
- [`CMTextJustificationValue`](cmtextjustificationvalue.md) — An integer value that describes the justification modes for text media.
- [Media Type Constants](media-type-constants.md) — Constants that represent media types.
- [Muxed Stream Types](muxed-stream-types.md) — Constants that represent muxed stream types.
- [Audio Codec Types](audio-codec-types.md) — Constants that represent audio codec types.
