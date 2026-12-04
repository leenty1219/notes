---
title: "canPerformReactionEffects"
path: /documentation/avfoundation/avcapturedevice/canperformreactioneffects
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/canperformreactioneffects
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# canPerformReactionEffects

*Instance Property*

A Boolean value that indicates whether you can perform reaction effects on a capture device.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var canPerformReactionEffects: Bool { get }
```

## Discussion

This value is [`true`](../../swift/true.md) when a device’s [`reactionEffectsEnabled`](reactioneffectsenabled.md) and its active format’s [`reactionEffectsSupported`](format/reactioneffectssupported.md) property values are [`true`](../../swift/true.md).

## See Also

### Performing reaction effects

- [`reactionEffectsEnabled`](reactioneffectsenabled.md) — A Boolean value that indicates whether the app supports performing reaction effects.
- [`availableReactionTypes`](availablereactiontypes.md) — A set of reactions types that a device supports performing.
- [`reactionEffectGesturesEnabled`](reactioneffectgesturesenabled.md) — A Boolean value that indicates whether gesture detection triggers reaction effects on the video stream.
- [`performEffect(for:)`](performeffect(for_)~9af4b2.md) — Performs the specified reaction type on the video stream.
- [`reactionEffectsInProgress`](reactioneffectsinprogress.md) — An array of reaction effects that the device is currently performing, sorted by timestamp.
- [`AVCaptureReactionEffectState`](../avcapturereactioneffectstate.md) — An object that reports the state of a reaction effect performed on a capture device.
