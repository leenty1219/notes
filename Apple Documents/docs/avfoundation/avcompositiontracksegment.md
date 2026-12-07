---
title: "AVCompositionTrackSegment"
path: /documentation/avfoundation/avcompositiontracksegment
url: https://developer.apple.com/documentation/avfoundation/avcompositiontracksegment
kind: class
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVCompositionTrackSegment

*Class*

A track segment that maps a time from the source media track to the composition track.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVCompositionTrackSegment
```

## Overview

You typically use this class to save a low-level representation of a composition.

## Topics

### Creating a segment

- [`init(timeRange:)`](avcompositiontracksegment/init(timerange_)~25e76c.md) — Creates an object that presents an empty composition track segment.
- [`init(url:trackID:sourceTimeRange:targetTimeRange:)`](avcompositiontracksegment/init(url_trackid_sourcetimerange_targettimerange_)-4rc2g~5b9402.md) — Creates an object that presents a segment of a media file that the specified URL references.

### Accessing segment properties

- [`sourceURL`](avcompositiontracksegment/sourceurl.md) — A URL of the container file whose media this track segment presents.
- [`sourceTrackID`](avcompositiontracksegment/sourcetrackid.md) — An identifier of a track in the container file whose media this track segment presents.
- [`isEmpty`](avcompositiontracksegment/isempty.md) — A Boolean value that indicates whether the segment is empty.

### Initializers

- [`init(URL:trackID:sourceTimeRange:targetTimeRange:)`](avcompositiontracksegment/init(url_trackid_sourcetimerange_targettimerange_)-9shbx~0224ed.md)
- [`init(URL:trackID:sourceTimeRange:targetTimeRange:)`](avcompositiontracksegment/init(url_trackid_sourcetimerange_targettimerange_)-qoz~dd4c4d.md)

## Relationships

### Inherits From

- [`AVAssetTrackSegment`](avassettracksegment.md) — An object that represents a time range segment of an asset track.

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

### Compositions

- [`AVComposition`](avcomposition.md) — An object that combines and arranges media from multiple assets into a single composite asset that you can play or process.
- [`AVCompositionTrack`](avcompositiontrack.md) — A track in a composition that presents media of a uniform type.
