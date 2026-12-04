---
title: "timelineOccupancy"
path: /documentation/avfoundation/avplayerinterstitialevent/timelineoccupancy-swift.property
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/timelineoccupancy-swift.property
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# timelineOccupancy

*Instance Property*

An event’s occupancy on the integrated timeline.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var timelineOccupancy: AVPlayerInterstitialEvent.TimelineOccupancy { get set }
```

## Discussion

The default value is [`AVPlayerInterstitialEvent.TimelineOccupancy.singlePoint`](timelineoccupancy-swift.enum/singlepoint.md).

## See Also

### Inspecting timeline occupancy

- [`AVPlayerInterstitialEvent.TimelineOccupancy`](timelineoccupancy-swift.enum.md) — Constants that specify how an event occupies time on an integrated timeline.
- [`supplementsPrimaryContent`](supplementsprimarycontent.md) — A Boolean value that indicates whether an event supplements the primary content and should present with the primary item.
- [`contentMayVary`](contentmayvary.md) — A Boolean value that indicates whether an event’s content is dynamic and the server may respond with different interstitial assets for other participants in a coordinated playback session.
- [`plannedDuration`](plannedduration.md) — The planned duration of the event.
