---
title: "addPeriodicTimeObserverForInterval:queue:usingBlock:"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/addperiodictimeobserverforinterval:queue:usingblock:
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/addperiodictimeobserverforinterval:queue:usingblock:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# addPeriodicTimeObserverForInterval:queue:usingBlock:

*Instance Method*

Requests invocation of a block during playback to report changing time.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
- (id<AVPlayerItemIntegratedTimelineObserver>) addPeriodicTimeObserverForInterval:(CMTime) interval queue:(dispatch_queue_t) queue usingBlock:(void (^)(CMTime time)) block;
```

## See Also

### Observing time changes

- [`addBoundaryTimeObserverForSegment:offsetsIntoSegment:queue:usingBlock:`](addboundarytimeobserverforsegment_offsetsintosegment_queue_usingblock_~71448a.md) — Requests invocation of a block when traversing an offset in a segment during playback.
- [`removeTimeObserver:`](removetimeobserver_~28532c.md) — Cancels a previously registered time observer.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
