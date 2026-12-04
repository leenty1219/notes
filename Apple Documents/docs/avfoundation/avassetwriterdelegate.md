---
title: "AVAssetWriterDelegate"
path: /documentation/avfoundation/avassetwriterdelegate
url: https://developer.apple.com/documentation/avfoundation/avassetwriterdelegate
kind: protocol
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# AVAssetWriterDelegate

*Protocol*

A delegate protocol that defines the methods to implement to respond to asset-writing events.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
protocol AVAssetWriterDelegate : NSObjectProtocol, Sendable
```

## Topics

### Responding to segment output

- [`assetWriter(_:didOutputSegmentData:segmentType:)`](avassetwriterdelegate/assetwriter(__didoutputsegmentdata_segmenttype_)~6a966f.md) — Tells the delegate that the asset writer output segment data.
- [`assetWriter(_:didOutputSegmentData:segmentType:segmentReport:)`](avassetwriterdelegate/assetwriter(__didoutputsegmentdata_segmenttype_segmentreport_)~82702a.md) — Tells the delegate that the asset writer output segment data and a report.
- [`AVAssetSegmentReport`](avassetsegmentreport.md) — An object that provides information about segment data.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring segment writing

- [`delegate`](avassetwriter/delegate.md) — A delegate object that responds to asset-writing events.
- [`preferredOutputSegmentInterval`](avassetwriter/preferredoutputsegmentinterval.md) — The interval of output segments that you prefer.
- [`initialSegmentStartTime`](avassetwriter/initialsegmentstarttime.md) — The start time of the initial segment.
- [`outputFileTypeProfile`](avassetwriter/outputfiletypeprofile.md) — A profile for the output file type.
- [`flushSegment()`](avassetwriter/flushsegment().md) — Closes the current segment and outputs it to a delegate method.
