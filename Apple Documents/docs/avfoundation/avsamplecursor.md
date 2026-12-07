---
title: "AVSampleCursor"
path: /documentation/avfoundation/avsamplecursor
url: https://developer.apple.com/documentation/avfoundation/avsamplecursor
kind: class
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AVSampleCursor

*Class*

An object that provides information about the media sample at the cursor’s current position.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 10.10+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
class AVSampleCursor
```

## Overview

You position a sample cursor at a specific media sample in a sequence of samples contained in a higher-level object, like an [`AVAssetTrack`](avassettrack.md). You can move it to a new position in that sequence either backwards or forwards, either in decode order or in presentation order. You can also request moving it according to a count of samples or a delta in time.

Use a sample cursor to get information about the media sample such as its duration, timestamps, dependency information, and so on. You can also use them to synchronously to perform I/O in order to load media data of one or more media samples into memory.

## Topics

### Navigating samples

- [`step(byDecodeTime:wasPinned:)`](avsamplecursor/step(bydecodetime_waspinned_)~ba4dde.md) — Moves the cursor by a given delta time on the decode timeline.
- [`step(byPresentationTime:wasPinned:)`](avsamplecursor/step(bypresentationtime_waspinned_)~70509e.md) — Moves the cursor by a given delta time on the presentation timeline.
- [`stepInDecodeOrder(byCount:)`](avsamplecursor/stepindecodeorder(bycount_)~8d34fd.md) — Moves the cursor a given number of samples in decode order.
- [`stepInPresentationOrder(byCount:)`](avsamplecursor/stepinpresentationorder(bycount_)~e4ef91.md) — Moves the cursor a given number of samples in presentation order.

### Getting timestamps

- [`decodeTimeStamp`](avsamplecursor/decodetimestamp.md) — The decode timestamp of the sample at the current position of the cursor.
- [`presentationTimeStamp`](avsamplecursor/presentationtimestamp.md) — The presentation timestamp of the sample at the current position of the cursor.

### Getting sample information

- [`currentChunkInfo`](avsamplecursor/currentchunkinfo.md) — A value that provides information about the chunk of samples to which the current sample belongs.
- [`AVSampleCursorChunkInfo`](avsamplecursorchunkinfo.md) — A value that provides information about a chunk of media samples.
- [`currentChunkStorageRange`](avsamplecursor/currentchunkstoragerange.md) — The sample range in the storage container to load together with the current sample as a chunk.
- [`AVSampleCursorStorageRange`](avsamplecursorstoragerange.md) — A structure that indicates the offset and length of storage for a media sample or its chunk.
- [`currentChunkStorageURL`](avsamplecursor/currentchunkstorageurl.md) — The URL of the storage container of the current sample and other samples to load in the same operation as a chunk.
- [`currentSampleDependencyInfo`](avsamplecursor/currentsampledependencyinfo.md) — The dependency information that describes relationships between a media sample and other media samples in the same sample sequence.
- [`AVSampleCursorDependencyInfo`](avsamplecursordependencyinfo.md) — A value for describing dependencies between a media sample and other media samples in the same sample sequence.
- [`currentSampleDuration`](avsamplecursor/currentsampleduration.md) — The decode duration of the sample at the cursor’s current position.
- [`currentSampleIndexInChunk`](avsamplecursor/currentsampleindexinchunk.md) — The index of the current sample within the chunk to which it belongs.
- [`currentSampleStorageRange`](avsamplecursor/currentsamplestoragerange.md) — The offset and length of the current sample in the current chunk storage URL.
- [`currentSampleSyncInfo`](avsamplecursor/currentsamplesyncinfo.md) — The synchronization information for the current sample for consideration when resynchronizing a decoder.
- [`AVSampleCursorSyncInfo`](avsamplecursorsyncinfo.md) — A structure that describes the attributes of media samples to consider when resynchronizing a decoder.
- [`copyCurrentSampleFormatDescription()`](avsamplecursor/copycurrentsampleformatdescription().md) — Returns the format description of the sample at the cursor’s current position.
- [`currentSampleAudioDependencyInfo`](avsamplecursor/currentsampleaudiodependencyinfo.md) — The independent decodability information for the audio sample.
- [`currentSampleDependencyAttachments`](avsamplecursor/currentsampledependencyattachments.md) — A dictionary of dependency-related sample buffer attachments.

### Accessing samples

- [`maySamplesWithEarlierDecodeTimeStampsHavePresentationTimeStamps(laterThan:)`](avsamplecursor/maysampleswithearlierdecodetimestampshavepresentationtimestamps(laterthan_)~fea281.md) — Determines whether a sample earlier in decode order can have a presentation timestamp later than that of the specified sample cursor.
- [`maySamplesWithLaterDecodeTimeStampsHavePresentationTimeStamps(earlierThan:)`](avsamplecursor/maysampleswithlaterdecodetimestampshavepresentationtimestamps(earlierthan_)~9e754a.md) — Determines whether a sample later in decode order can have a presentation timestamp earlier than that of the specified sample cursor.
- [`samplesRequiredForDecoderRefresh`](avsamplecursor/samplesrequiredfordecoderrefresh.md) — The number of samples prior to the current sample, in decode order, the decoder requires to achieve a coherent output at the current decode time.

### Comparing sample cursors

- [`comparePositionInDecodeOrder(withPositionOf:)`](avsamplecursor/comparepositionindecodeorder(withpositionof_)~55ad62.md) — Compares the relative positions of two sample cursors and returns their relative positions.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sample cursors

- [`AVSampleCursorSyncInfo`](avsamplecursorsyncinfo.md) — A structure that describes the attributes of media samples to consider when resynchronizing a decoder.
- [`AVSampleCursorDependencyInfo`](avsamplecursordependencyinfo.md) — A value for describing dependencies between a media sample and other media samples in the same sample sequence.
- [`AVSampleCursorAudioDependencyInfo`](avsamplecursoraudiodependencyinfo.md) — A structure that describes the independent decodability of audio samples.
- [`AVSampleCursorStorageRange`](avsamplecursorstoragerange.md) — A structure that indicates the offset and length of storage for a media sample or its chunk.
- [`AVSampleCursorChunkInfo`](avsamplecursorchunkinfo.md) — A value that provides information about a chunk of media samples.
