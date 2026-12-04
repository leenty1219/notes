---
title: "startTime"
path: /documentation/avfoundation/avcapturereactioneffectstate/starttime
url: https://developer.apple.com/documentation/avfoundation/avcapturereactioneffectstate/starttime
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# startTime

*Instance Property*

The presentation time of the first frame where the system renders the effect.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var startTime: CMTime { get }
```

## See Also

### Configuring the effect state

- [`reactionType`](reactiontype.md) — The type of reaction.
- [`AVCaptureReactionType`](../avcapturereactiontype.md) — Constants that indicate the type of reaction that an effect can perform.
- [`endTime`](endtime.md) — The presentation time of the first frame following the end of a reaction effect.
