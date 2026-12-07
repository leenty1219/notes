---
title: "AVAssetTrackGroup"
path: /documentation/avfoundation/avassettrackgroup
url: https://developer.apple.com/documentation/avfoundation/avassettrackgroup
kind: class
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVAssetTrackGroup

*Class*

A group of related tracks in an asset.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVAssetTrackGroup
```

## Overview

A track group describes a group of related alternative tracks, only one of which should play at a time. Groups of alternative tracks typically contain variations of the same content, like subtitles in multiple translations.

You can inspect an asset’s track groups by loading the value of its [`trackGroups`](avpartialasyncproperty/trackgroups.md) property.

## Topics

### Getting track ID values

- [`trackIDs`](avassettrackgroup/trackids.md) — The IDs of the tracks in the group.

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

### Assets

- [`AVAsset`](avasset.md) — An object that models timed audiovisual media.
- [`AVURLAsset`](avurlasset.md) — An asset that represents media at a local or remote URL.
- [`AVAssetTrack`](avassettrack.md) — An object that models a track of media that an asset contains.
- [`AVAssetTrackSegment`](avassettracksegment.md) — An object that represents a time range segment of an asset track.
