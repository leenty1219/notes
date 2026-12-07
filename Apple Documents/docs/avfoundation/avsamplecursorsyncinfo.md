---
title: "AVSampleCursorSyncInfo"
path: /documentation/avfoundation/avsamplecursorsyncinfo
url: https://developer.apple.com/documentation/avfoundation/avsamplecursorsyncinfo
kind: struct
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVSampleCursorSyncInfo

*Structure*

A structure that describes the attributes of media samples to consider when resynchronizing a decoder.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct AVSampleCursorSyncInfo
```

## Topics

### Sync information

- [`sampleIsFullSync`](avsamplecursorsyncinfo/sampleisfullsync.md) — A Boolean value that indicates whether a sample is a full sync sample.
- [`sampleIsPartialSync`](avsamplecursorsyncinfo/sampleispartialsync.md) — A Boolean value that indicates whether a sample is a partial sync sample.
- [`sampleIsDroppable`](avsamplecursorsyncinfo/sampleisdroppable.md) — A Boolean value that indicates whether a sample is droppable.

### Initializers

- [`init()`](avsamplecursorsyncinfo/init().md) — Creates a sample cursor sync information structure.
- [`init(sampleIsFullSync:sampleIsPartialSync:sampleIsDroppable:)`](avsamplecursorsyncinfo/init(sampleisfullsync_sampleispartialsync_sampleisdroppable_)~02c9ba.md) — Creates a sample cursor sync information structure with media sample information.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Sample cursors

- [`AVSampleCursor`](avsamplecursor.md) — An object that provides information about the media sample at the cursor’s current position.
- [`AVSampleCursorDependencyInfo`](avsamplecursordependencyinfo.md) — A value for describing dependencies between a media sample and other media samples in the same sample sequence.
- [`AVSampleCursorAudioDependencyInfo`](avsamplecursoraudiodependencyinfo.md) — A structure that describes the independent decodability of audio samples.
- [`AVSampleCursorStorageRange`](avsamplecursorstoragerange.md) — A structure that indicates the offset and length of storage for a media sample or its chunk.
- [`AVSampleCursorChunkInfo`](avsamplecursorchunkinfo.md) — A value that provides information about a chunk of media samples.
