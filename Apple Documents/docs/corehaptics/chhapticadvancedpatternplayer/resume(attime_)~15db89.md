---
title: "resume(atTime:)"
path: /documentation/corehaptics/chhapticadvancedpatternplayer/resume(attime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticadvancedpatternplayer/resume(attime:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# resume(atTime:)

*Instance Method*

Resumes playing a paused haptic.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func resume(atTime time: TimeInterval) throws
```

## Parameters

- `time`: The time in the haptic pattern at which to resume playback.

## See Also

### Controlling Playback

- [`pause(atTime:)`](pause(attime_)~dd43eb.md) — Pauses the haptic player during playback.
- [`seek(toOffset:)`](seek(tooffset_)~b2d1ec.md) — Jumps to the specified offset time in playing the haptic.
