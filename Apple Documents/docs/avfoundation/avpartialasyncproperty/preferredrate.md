---
title: "preferredRate"
path: /documentation/avfoundation/avpartialasyncproperty/preferredrate
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/preferredrate
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# preferredRate

*Type Property*

The asset’s rate preference for playing its media.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var preferredRate: AVAsyncProperty<Root, Float> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading asset preferences

- [`preferredVolume`](preferredvolume-20mb3.md) — The asset’s volume preference for playing its audible media.
- [`preferredTransform`](preferredtransform-80d13.md) — The asset’s transform preference to apply to its visual content during presentation or processing.
- [`preferredDisplayCriteria`](preferreddisplaycriteria.md) — The asset’s display mode preference for optimal playback of its content.
- [`AVDisplayCriteria`](../avdisplaycriteria.md) — An object the system uses to guide the selection of a display mode in tvOS.
