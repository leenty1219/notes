---
title: "AVPlayerItemIntegratedTimelineObserver"
path: /documentation/avfoundation/avplayeritemintegratedtimelineobserver
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimelineobserver
kind: protocol
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# AVPlayerItemIntegratedTimelineObserver

*Protocol*

A protocol for objects that perform timeline observations.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
protocol AVPlayerItemIntegratedTimelineObserver : NSObjectProtocol
```

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Observing time changes

- [`periodicTimes(forInterval:)`](avplayeritemintegratedtimeline/periodictimes(forinterval_)~1460c8.md) — Returns an asynchronous sequence of times periodically as playback progresses.
- [`boundaryTimes(for:offsetsIntoSegment:)`](avplayeritemintegratedtimeline/boundarytimes(for_offsetsintosegment_)~9a5253.md) — Returns an asynchronous sequence of times whenever playback reaches a segment time in the segment.
- [`AVPlayerItemIntegratedTimeline.BoundaryTimes`](avplayeritemintegratedtimeline/boundarytimes.md) — An asynchronous sequence of boundary time values.
- [`AVPlayerItemIntegratedTimeline.PeriodicTimes`](avplayeritemintegratedtimeline/periodictimes.md) — An asynchronous sequence of periodic time values.
