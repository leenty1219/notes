---
title: "AVAssetSegmentReportSampleInformation"
path: /documentation/avfoundation/avassetsegmentreportsampleinformation
url: https://developer.apple.com/documentation/avfoundation/avassetsegmentreportsampleinformation
kind: class
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# AVAssetSegmentReportSampleInformation

*Class*

An object that provides information about sample data in a track.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class AVAssetSegmentReportSampleInformation
```

## Topics

### Inspecting the information

- [`presentationTimeStamp`](avassetsegmentreportsampleinformation/presentationtimestamp.md) — The presentation timestamp (PTS) of a sample.
- [`offset`](avassetsegmentreportsampleinformation/offset.md) — The offset of a sample in the segment.
- [`length`](avassetsegmentreportsampleinformation/length.md) — The length of the sample data.
- [`isSyncSample`](avassetsegmentreportsampleinformation/issyncsample.md) — A Boolean value that indicates whether the sample is a key frame.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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

### Inspecting a report

- [`trackID`](avassetsegmenttrackreport/trackid.md) — A persistent unique identifier for a track.
- [`mediaType`](avassetsegmenttrackreport/mediatype.md) — The type of media a track contains.
- [`duration`](avassetsegmenttrackreport/duration.md) — The duration of a track.
- [`earliestPresentationTimeStamp`](avassetsegmenttrackreport/earliestpresentationtimestamp.md) — The earliest presentation timestamp (PTS) for this track.
- [`firstVideoSampleInformation`](avassetsegmenttrackreport/firstvideosampleinformation.md) — Information about the first video sample in a track.
