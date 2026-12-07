---
title: "periodicTimes(forInterval:)"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/periodictimes(forinterval:)
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/periodictimes(forinterval:)
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# periodicTimes(forInterval:)

*Instance Method*

Returns an asynchronous sequence of times periodically as playback progresses.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
func periodicTimes(forInterval: CMTime) -> AVPlayerItemIntegratedTimeline.PeriodicTimes
```

## See Also

### Observing time changes

- [`boundaryTimes(for:offsetsIntoSegment:)`](boundarytimes(for_offsetsintosegment_)~9a5253.md) — Returns an asynchronous sequence of times whenever playback reaches a segment time in the segment.
- [`AVPlayerItemIntegratedTimeline.BoundaryTimes`](boundarytimes.md) — An asynchronous sequence of boundary time values.
- [`AVPlayerItemIntegratedTimeline.PeriodicTimes`](periodictimes.md) — An asynchronous sequence of periodic time values.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
