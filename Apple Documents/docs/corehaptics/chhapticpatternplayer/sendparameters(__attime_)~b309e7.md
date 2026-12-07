---
title: "sendParameters(_:atTime:)"
path: /documentation/corehaptics/chhapticpatternplayer/sendparameters(_:attime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticpatternplayer/sendparameters(_:attime:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# sendParameters(_:atTime:)

*Instance Method*

Sends an array of haptic parameters, starting at the specified time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func sendParameters(_ parameters: [CHHapticDynamicParameter], atTime time: TimeInterval) throws
```

## Parameters

- `parameters`: An array of dynamic parameters to send together.
- `time`: The time at which to send the dynamic parameters.

## Discussion

If `time` is `0` or any value less than the haptic engine’s [`currentTime`](../chhapticengine/currenttime.md), this method sends parameters immediately.

## See Also

### Sending Parameters to a Haptic

- [`scheduleParameterCurve(_:atTime:)`](scheduleparametercurve(__attime_)~9a6968.md) — Schedules a parameter curve to begin transitioning a parameter at a certain time.
