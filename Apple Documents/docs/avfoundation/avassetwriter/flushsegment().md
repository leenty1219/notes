---
title: "flushSegment()"
path: /documentation/avfoundation/avassetwriter/flushsegment()
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/flushsegment()
kind: method
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# flushSegment()

*Instance Method*

Closes the current segment and outputs it to a delegate method.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
func flushSegment()
```

## Discussion

Call this method only when the [`preferredOutputSegmentInterval`](preferredoutputsegmentinterval.md) property value is [`indefinite`](../../coremedia/cmtime/indefinite.md).

## See Also

### Configuring segment writing

- [`delegate`](delegate.md) — A delegate object that responds to asset-writing events.
- [`AVAssetWriterDelegate`](../avassetwriterdelegate.md) — A delegate protocol that defines the methods to implement to respond to asset-writing events.
- [`preferredOutputSegmentInterval`](preferredoutputsegmentinterval.md) — The interval of output segments that you prefer.
- [`initialSegmentStartTime`](initialsegmentstarttime.md) — The start time of the initial segment.
- [`outputFileTypeProfile`](outputfiletypeprofile.md) — A profile for the output file type.
