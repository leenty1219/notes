---
title: "reactionType"
path: /documentation/avfoundation/avcapturereactioneffectstate/reactiontype
url: https://developer.apple.com/documentation/avfoundation/avcapturereactioneffectstate/reactiontype
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# reactionType

*Instance Property*

The type of reaction.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var reactionType: AVCaptureReactionType { get }
```

## Discussion

There may be multiple reactions of the same type at a given time. Some may come from calls to [`performEffect(for:)`](../avcapturedevice/performeffect(for_)~9af4b2.md) and others from gesture detection.

## See Also

### Configuring the effect state

- [`AVCaptureReactionType`](../avcapturereactiontype.md) — Constants that indicate the type of reaction that an effect can perform.
- [`startTime`](starttime.md) — The presentation time of the first frame where the system renders the effect.
- [`endTime`](endtime.md) — The presentation time of the first frame following the end of a reaction effect.
