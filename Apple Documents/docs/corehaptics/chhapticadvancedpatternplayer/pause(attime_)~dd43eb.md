---
title: "pause(atTime:)"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/pause(attime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/pause(attime:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# pause(atTime:)

*Instance Method*

Pauses the haptic player during playback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func pause(atTime time: TimeInterval) throws
```

## Parameters

- `time`: The time in the haptic pattern at which to pause playback.

## See Also

### Controlling Playback

- [`resume(atTime:)`](resume(attime_)~15db89.md) — Resumes playing a paused haptic.
- [`seek(toOffset:)`](seek(tooffset_)~b2d1ec.md) — Jumps to the specified offset time in playing the haptic.
