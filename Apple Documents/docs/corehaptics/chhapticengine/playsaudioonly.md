---
title: "playsAudioOnly"
path: /documentation/corehaptics/chhapticengine/playsaudioonly
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/playsaudioonly
kind: property
module: Core Haptics
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# playsAudioOnly

*Instance Property*

A Boolean value that indicates whether the engine ignores haptic events and plays audio events only.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var playsAudioOnly: Bool { get set }
```

## Discussion

If you set a new value on a running engine, you must restart the engine for the change to take effect.

The default value is [`false`](../../swift/false.md).

## See Also

### Modifying Playback Properties

- [`playsHapticsOnly`](playshapticsonly.md) — A Boolean value that indicates whether the engine ignores audio events.
- [`isMutedForAudio`](ismutedforaudio.md) — A Boolean value that indicates whether the engine mutes audio.
- [`isMutedForHaptics`](ismutedforhaptics.md) — A Boolean value that indicates whether the engine mutes haptics.
