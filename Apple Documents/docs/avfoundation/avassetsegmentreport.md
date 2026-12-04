---
title: "AVAssetSegmentReport"
path: /documentation/avfoundation/avassetsegmentreport
url: https://developer.apple.com/documentation/avfoundation/avassetsegmentreport
kind: class
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# AVAssetSegmentReport

*Class*

An object that provides information about segment data.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
class AVAssetSegmentReport
```

## Overview

You receive a segment report through the [`assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)`](avassetwriterdelegate/assetwriter(__didoutputsegmentdata_segmenttype_segmentreport_)~82702a.md) delegate method.

## Topics

### Inspecting a report

- [`segmentType`](avassetsegmentreport/segmenttype.md) — The type of segment data.
- [`AVAssetSegmentType`](avassetsegmenttype.md) — Constants that define the type of a segment.
- [`trackReports`](avassetsegmentreport/trackreports.md) — The reports for the segment’s track data.
- [`AVAssetSegmentTrackReport`](avassetsegmenttrackreport.md) — An object that provides information on a track in segment data.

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

### Responding to segment output

- [`assetWriter(_:didOutputSegmentData:segmentType:)`](avassetwriterdelegate/assetwriter(__didoutputsegmentdata_segmenttype_)~6a966f.md) — Tells the delegate that the asset writer output segment data.
- [`assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)`](avassetwriterdelegate/assetwriter(__didoutputsegmentdata_segmenttype_segmentreport_)~82702a.md) — Tells the delegate that the asset writer output segment data and a report.
