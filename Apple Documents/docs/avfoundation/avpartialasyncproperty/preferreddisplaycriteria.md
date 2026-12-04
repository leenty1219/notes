---
title: "preferredDisplayCriteria"
path: /documentation/avfoundation/avpartialasyncproperty/preferreddisplaycriteria
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferreddisplaycriteria
kind: property
module: AVFoundation
platforms: "tvOS 15.0+, visionOS 1.0+"
---

# preferredDisplayCriteria

*Type Property*

The asset’s display mode preference for optimal playback of its content.

**Availability:** tvOS 15.0+, visionOS 1.0+

```swift
static var preferredDisplayCriteria: AVAsyncProperty<Root, AVDisplayCriteria> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading asset preferences

- [`preferredRate`](preferredrate.md) — The asset’s rate preference for playing its media.
- [`preferredVolume`](preferredvolume-20mb3.md) — The asset’s volume preference for playing its audible media.
- [`preferredTransform`](preferredtransform-80d13.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`AVDisplayCriteria`](../avdisplaycriteria.md) — An object the system uses to guide the selection of a display mode in tvOS.
