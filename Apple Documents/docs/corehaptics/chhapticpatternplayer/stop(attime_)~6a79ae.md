---
title: "stop(atTime:)"
path: /documentation/corehaptics/chhapticpatternplayer/stop(attime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpatternplayer/stop(attime:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# stop(atTime:)

*Instance Method*

Stops playing the pattern at the specified time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func stop(atTime time: TimeInterval) throws
```

## Parameters

- `time`: The time at which to stop playing the pattern.

## Discussion

If `time` is `0` or any value less than the haptic engine’s [`currentTime`](../chhapticengine/currenttime.md), the pattern stops playing immediately.

## See Also

### Starting and Stopping Playback

- [`start(atTime:)`](start(attime_)~8cd14c.md) — Starts playing the pattern at the specified time.
- [`cancel()`](cancel().md) — Stops the pattern player immediately and returns the specified error.
