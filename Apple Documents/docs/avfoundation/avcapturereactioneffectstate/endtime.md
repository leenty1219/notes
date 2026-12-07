---
title: "endTime"
path: /documentation/avfoundation/avcapturereactioneffectstate/endtime
url: https://developer.apple.com/documentation/avfoundation/avcapturereactioneffectstate/endtime
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# endTime

*Instance Property*

The presentation time of the first frame following the end of a reaction effect.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var endTime: CMTime { get }
```

## Discussion

The value is [`invalid`](../../coremedia/cmtime/invalid.md) while the effect is in progress, but changes to a valid time when the reaction effect completes and the system removes it from the list of [`reactionEffectsInProgress`](../avcapturedevice/reactioneffectsinprogress.md).

## See Also

### Configuring the effect state

- [`reactionType`](reactiontype.md) — The type of reaction.
- [`AVCaptureReactionType`](../avcapturereactiontype.md) — Constants that indicate the type of reaction that an effect can perform.
- [`startTime`](starttime.md) — The presentation time of the first frame where the system renders the effect.
