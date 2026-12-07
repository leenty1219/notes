---
title: "AVMovieTrack"
path: /documentation/avfoundation/avmovietrack
url: https://developer.apple.com/documentation/avfoundation/avmovietrack
kind: class
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+"
---

# AVMovieTrack

*Class*

A track in a movie that conforms to the QuickTime or ISO base media file format.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 6.0+

```swift
class AVMovieTrack
```

## Topics

### Retrieving track information

- [`alternateGroupID`](avmovietrack/alternategroupid.md) — A value that identifies the track as a member of a particular alternate group.
- [`mediaDataStorage`](avmovietrack/mediadatastorage.md) — The storage container for media data added to a track.
- [`mediaDecodeTimeRange`](avmovietrack/mediadecodetimerange.md) — A range of decode times for the track’s media.
- [`mediaPresentationTimeRange`](avmovietrack/mediapresentationtimerange.md) — A range of presentation times for the track’s media.

## Relationships

### Inherits From

- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.

### Inherited By

- [`AVFragmentedMovieTrack`](avfragmentedmovietrack.md) — An object that represents a track in a fragmented movie.
- [`AVMutableMovieTrack`](avmutablemovietrack.md) — A mutable track that conforms to the QuickTime or ISO base media file format.

### Conforms To

- [`AVAsynchronousKeyValueLoading`](avasynchronouskeyvalueloading.md) — A protocol that defines the interface to load media data asynchronously.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Movies

- [`AVMovie`](avmovie.md) — An object that represents an audiovisual container that conforms to the QuickTime movie file format or a related format like MPEG-4.
