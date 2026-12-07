---
title: "delegate"
path: /documentation/avfoundation/avassetwriter/delegate
url: https://developer.apple.com/documentation/avfoundation/avassetwriter/delegate
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

A delegate object that responds to asset-writing events.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
weak var delegate: (any AVAssetWriterDelegate)? { get set }
```

## See Also

### Configuring segment writing

- [`AVAssetWriterDelegate`](../avassetwriterdelegate.md) — A delegate protocol that defines the methods to implement to respond to asset-writing events.
- [`preferredOutputSegmentInterval`](preferredoutputsegmentinterval.md) — The interval of output segments that you prefer.
- [`initialSegmentStartTime`](initialsegmentstarttime.md) — The start time of the initial segment.
- [`outputFileTypeProfile`](outputfiletypeprofile.md) — A profile for the output file type.
- [`flushSegment()`](flushsegment().md) — Closes the current segment and outputs it to a delegate method.
