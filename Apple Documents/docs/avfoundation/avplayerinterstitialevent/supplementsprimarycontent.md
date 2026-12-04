---
title: "supplementsPrimaryContent"
path: /documentation/avfoundation/avplayerinterstitialevent/supplementsprimarycontent
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/supplementsprimarycontent
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# supplementsPrimaryContent

*Instance Property*

A Boolean value that indicates whether an event supplements the primary content and should present with the primary item.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
var supplementsPrimaryContent: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md).

## See Also

### Inspecting timeline occupancy

- [`timelineOccupancy`](timelineoccupancy-swift.property.md) — An event’s occupancy on the integrated timeline.
- [`AVPlayerInterstitialEvent.TimelineOccupancy`](timelineoccupancy-swift.enum.md) — Constants that specify how an event occupies time on an integrated timeline.
- [`contentMayVary`](contentmayvary.md) — A Boolean value that indicates whether an event’s content is dynamic and the server may respond with different interstitial assets for other participants in a coordinated playback session.
- [`plannedDuration`](plannedduration.md) — The planned duration of the event.
