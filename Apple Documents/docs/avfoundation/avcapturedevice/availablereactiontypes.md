---
title: "availableReactionTypes"
path: /documentation/avfoundation/avcapturedevice/availablereactiontypes
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/availablereactiontypes
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# availableReactionTypes

*Instance Property*

A set of reactions types that a device supports performing.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var availableReactionTypes: Set<AVCaptureReactionType> { get }
```

## Discussion

The list may differ between devices, and may change for a specific device when it’s active format changes.

This property is key-value observable.

## See Also

### Performing reaction effects

- [`reactionEffectsEnabled`](reactioneffectsenabled.md) — A Boolean value that indicates whether the app supports performing reaction effects.
- [`canPerformReactionEffects`](canperformreactioneffects.md) — A Boolean value that indicates whether you can perform reaction effects on a capture device.
- [`reactionEffectGesturesEnabled`](reactioneffectgesturesenabled.md) — A Boolean value that indicates whether gesture detection triggers reaction effects on the video stream.
- [`performEffect(for:)`](performeffect(for_)~9af4b2.md) — Performs the specified reaction type on the video stream.
- [`reactionEffectsInProgress`](reactioneffectsinprogress.md) — An array of reaction effects that the device is currently performing, sorted by timestamp.
- [`AVCaptureReactionEffectState`](../avcapturereactioneffectstate.md) — An object that reports the state of a reaction effect performed on a capture device.
