---
title: "start(atTime:)"
path: /documentation/corehaptics/chhapticpatternplayer/start(attime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpatternplayer/start(attime:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# start(atTime:)

*Instance Method*

Starts playing the pattern at the specified time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func start(atTime time: TimeInterval) throws
```

## Parameters

- `time`: The time from which to start playing the pattern.

## Mentioned in

- [Playing a single-tap haptic pattern](../playing-a-single-tap-haptic-pattern.md)

## Discussion

If `time` is `0` or any value less than the haptic engine’s [`currentTime`](../chhapticengine/currenttime.md), the pattern starts playing immediately. If you call this method on a player that’s already playing, it restarts itself at the beginning of the pattern.

## See Also

### Starting and Stopping Playback

- [`stop(atTime:)`](stop(attime_)~6a79ae.md) — Stops playing the pattern at the specified time.
- [`cancel()`](cancel().md) — Stops the pattern player immediately and returns the specified error.
