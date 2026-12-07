---
title: "removeTimeObserver:"
path: /documentation/avfoundation/avplayeritemintegratedtimeline/removetimeobserver:
url: https://developer.apple.com/documentation/avfoundation/avplayeritemintegratedtimeline/removetimeobserver:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# removeTimeObserver:

*Instance Method*

Cancels a previously registered time observer.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```occ
- (void) removeTimeObserver:(id<AVPlayerItemIntegratedTimelineObserver>) observer;
```

## See Also

### Observing time changes

- [`addPeriodicTimeObserverForInterval:queue:usingBlock:`](addperiodictimeobserverforinterval_queue_usingblock_~9353fa.md) — Requests invocation of a block during playback to report changing time.
- [`addBoundaryTimeObserverForSegment:offsetsIntoSegment:queue:usingBlock:`](addboundarytimeobserverforsegment_offsetsintosegment_queue_usingblock_~71448a.md) — Requests invocation of a block when traversing an offset in a segment during playback.
- [`AVPlayerItemIntegratedTimelineObserver`](../avplayeritemintegratedtimelineobserver.md) — A protocol for objects that perform timeline observations.
