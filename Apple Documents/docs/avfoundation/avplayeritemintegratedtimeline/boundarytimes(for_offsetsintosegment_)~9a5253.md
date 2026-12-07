---
title: "boundaryTimes(for:offsetsIntoSegment:)"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/boundarytimes(for:offsetsintosegment:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/boundarytimes(for:offsetsintosegment:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# boundaryTimes(for:offsetsIntoSegment:)

*Instance Method*

Returns an asynchronous sequence of times whenever playback reaches a segment time in the segment.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func boundaryTimes(for segment: AVPlayerItemSegment, offsetsIntoSegment: [CMTime]) -> AVPlayerItemIntegratedTimeline.BoundaryTimes
```

## See Also

### Observing time changes

- [`periodicTimes(forInterval:)`](periodictimes(forinterval_)~1460c8.md) — Returns an asynchronous sequence of times periodically as playback progresses.
- [`AVPlayerItemIntegratedTimeline.BoundaryTimes`](boundarytimes.md) — An asynchronous sequence of boundary time values.
- [`AVPlayerItemIntegratedTimeline.PeriodicTimes`](periodictimes.md) — An asynchronous sequence of periodic time values.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
