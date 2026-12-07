---
title: "initialSegmentStartTime"
path: /documentation/avfoundation/avassetwriter/initialsegmentstarttime
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/initialsegmentstarttime
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# initialSegmentStartTime

*Instance Property*

The start time of the initial segment.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
var initialSegmentStartTime: CMTime { get set }
```

## Discussion

This value is relevant only when the [`preferredOutputSegmentInterval`](preferredoutputsegmentinterval.md) property value is positive numeric, in which case you must set a numeric time.

You can’t change this value after writing starts.

## See Also

### Configuring segment writing

- [`delegate`](delegate.md) — A delegate object that responds to asset-writing events.
- [`AVAssetWriterDelegate`](../avassetwriterdelegate.md) — A delegate protocol that defines the methods to implement to respond to asset-writing events.
- [`preferredOutputSegmentInterval`](preferredoutputsegmentinterval.md) — The interval of output segments that you prefer.
- [`outputFileTypeProfile`](outputfiletypeprofile.md) — A profile for the output file type.
- [`flushSegment()`](flushsegment().md) — Closes the current segment and outputs it to a delegate method.
