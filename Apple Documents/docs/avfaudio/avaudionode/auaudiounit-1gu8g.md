---
title: "auAudioUnit"
path: /documentation/avfaudio/avaudionode/auaudiounit-1gu8g
url: https://developer.apple.com/documentation/avfaudio/avaudionode/auaudiounit-1gu8g
kind: property
module: AVFAudio
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# auAudioUnit

*Instance Property*

An audio unit object that wraps or underlies the implementation’s audio unit.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
@export(implementation) var auAudioUnit: AUAudioUnit { get }
```

## Discussion

This provides an [`AUAudioUnit`](../../audiotoolbox/auaudiounit.md) that either wraps or underlies the implementation’s audio unit, depending on how the app packages the audio unit. Apps interact with this to control custom properties, select presets, and change parameters.

Don’t perform operations directly on the audio unit that may conflict with the engine’s state, which includes changing the initialization state, stream formats, channel layouts, or connections to other audio units.

## See Also

### Getting audio node properties

- [`withAUAudioUnit(_:)`](withauaudiounit(__)~f1902e.md) — Provides scoped access to the node’s AUAudioUnit
- [`latency`](latency.md) — The processing latency of the node, in seconds.
- [`outputPresentationLatency`](outputpresentationlatency.md) — The maximum render pipeline latency downstream of the node, in seconds.
