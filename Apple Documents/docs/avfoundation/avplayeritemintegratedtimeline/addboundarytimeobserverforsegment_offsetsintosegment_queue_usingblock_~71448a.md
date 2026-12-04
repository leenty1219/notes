---
title: "addBoundaryTimeObserverForSegment:offsetsIntoSegment:queue:usingBlock:"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/addboundarytimeobserverforsegment:offsetsintosegment:queue:usingblock:
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/addboundarytimeobserverforsegment:offsetsintosegment:queue:usingblock:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# addBoundaryTimeObserverForSegment:offsetsIntoSegment:queue:usingBlock:

*Instance Method*

Requests invocation of a block when traversing an offset in a segment during playback.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
- (id<AVPlayerItemIntegratedTimelineObserver>) addBoundaryTimeObserverForSegment:(AVPlayerItemSegment *) segment offsetsIntoSegment:(NSArray *) offsetsIntoSegment queue:(dispatch_queue_t) queue usingBlock:(void (^)(BOOL success)) block;
```

## See Also

### Observing time changes

- [`addPeriodicTimeObserverForInterval:queue:usingBlock:`](addperiodictimeobserverforinterval_queue_usingblock_~9353fa.md) — Requests invocation of a block during playback to report changing time.
- [`removeTimeObserver:`](removetimeobserver_~28532c.md) — Cancels a previously registered time observer.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
