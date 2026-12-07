---
title: "AVAssetTrackSegment"
path: /documentation/avfoundation/avassettracksegment
url: https://developer.apple.com/documentation/avfoundation/avassettracksegment
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVAssetTrackSegment

*Class*

An object that represents a time range segment of an asset track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVAssetTrackSegment
```

## Topics

### Retrieving segment information

- [`timeMapping`](avassettracksegment/timemapping.md) — The time range of the track that this segment presents.
- [`isEmpty`](avassettracksegment/isempty.md) — A Boolean value that indicates whether the segment is empty.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`AVCompositionTrackSegment`](avcompositiontracksegment.md) — A track segment that maps a time from the source media track to the composition track.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Assets

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.
- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.
- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.
- [`AVAssetTrackGroup`](avassettrackgroup.md) — A group of related tracks in an asset.
