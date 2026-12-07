---
title: "AVPlayerItemIntegratedTimeline.BoundaryTimes"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/boundarytimes
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/boundarytimes
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# AVPlayerItemIntegratedTimeline.BoundaryTimes

*Structure*

An asynchronous sequence of boundary time values.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct BoundaryTimes
```

## Topics

### Iterating elements

- [`AVPlayerItemIntegratedTimeline.BoundaryTimes.Iterator`](boundarytimes/iterator.md)

## Relationships

### Conforms To

- [`AsyncSequence`](../../swift/asyncsequence.md) — A type that provides asynchronous, sequential, iterated access to its elements.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Observing time changes

- [`periodicTimes(forInterval:)`](periodictimes(forinterval_)~1460c8.md) — Returns an asynchronous sequence of times periodically as playback progresses.
- [`boundaryTimes(for:offsetsIntoSegment:)`](boundarytimes(for_offsetsintosegment_)~9a5253.md) — Returns an asynchronous sequence of times whenever playback reaches a segment time in the segment.
- [`AVPlayerItemIntegratedTimeline.PeriodicTimes`](periodictimes.md) — An asynchronous sequence of periodic time values.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
