---
title: "seek(toOffset:)"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/seek(tooffset:)
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/seek(tooffset:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# seek(toOffset:)

*Instance Method*

Jumps to the specified offset time in playing the haptic.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func seek(toOffset offsetTime: TimeInterval) throws
```

## Parameters

- `offsetTime`: The time in the haptic pattern at which to seek playback.

## See Also

### Controlling Playback

- [`pause(atTime:)`](pause(attime_)~dd43eb.md) — Pauses the haptic player during playback.
- [`resume(atTime:)`](resume(attime_)~15db89.md) — Resumes playing a paused haptic.
