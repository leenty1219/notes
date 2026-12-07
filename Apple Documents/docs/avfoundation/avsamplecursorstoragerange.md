---
title: "AVSampleCursorStorageRange"
path: /documentation/avfoundation/avsamplecursorstoragerange
url: https://developer.apple.com/documentation/avfoundation/avsamplecursorstoragerange
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleCursorStorageRange

*Structure*

A structure that indicates the offset and length of storage for a media sample or its chunk.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVSampleCursorStorageRange
```

## Topics

### Storage range

- [`offset`](avsamplecursorstoragerange/offset.md) — The offset of the first byte of storage that a media sample or its chunk occupies.
- [`length`](avsamplecursorstoragerange/length.md) — The count of bytes of storage that a media sample or its chunk occupies.

### Initializers

- [`init()`](avsamplecursorstoragerange/init().md) — Creates a storage range structure.
- [`init(offset:length:)`](avsamplecursorstoragerange/init(offset_length_)~acd1b6.md) — Creates a storage range structure with offset and length values.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Sample cursors

- [`AVSampleCursor`](avsamplecursor.md) — An object that provides information about the media sample at the cursor’s current position.
- [`AVSampleCursorSyncInfo`](avsamplecursorsyncinfo.md) — A structure that describes the attributes of media samples to consider when resynchronizing a decoder.
- [`AVSampleCursorDependencyInfo`](avsamplecursordependencyinfo.md) — A value for describing dependencies between a media sample and other media samples in the same sample sequence.
- [`AVSampleCursorAudioDependencyInfo`](avsamplecursoraudiodependencyinfo.md) — A structure that describes the independent decodability of audio samples.
- [`AVSampleCursorChunkInfo`](avsamplecursorchunkinfo.md) — A value that provides information about a chunk of media samples.
