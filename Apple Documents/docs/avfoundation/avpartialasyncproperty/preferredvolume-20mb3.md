---
title: "preferredVolume"
path: /documentation/avfoundation/avpartialasyncproperty/preferredvolume-20mb3
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferredvolume-20mb3
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# preferredVolume

*Type Property*

The asset’s volume preference for playing its audible media.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var preferredVolume: AVAsyncProperty<Root, Float> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

The preferred volume for an audio track is typically, but not always, `1.0`. For nonaudible tracks, the value is `0.0`.

## See Also

### Loading asset preferences

- [`preferredRate`](preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredTransform`](preferredtransform-80d13.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredDisplayCriteria`](preferreddisplaycriteria.md) — The asset’s display mode preference for optimal playback of its content.
- [`AVDisplayCriteria`](../avdisplaycriteria.md) — An object the system uses to guide the selection of a display mode in tvOS.
