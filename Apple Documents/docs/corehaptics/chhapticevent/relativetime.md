---
title: "relativeTime"
path: /documentation/corehaptics/chhapticevent/relativetime
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/relativetime
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# relativeTime

*Instance Property*

The start time of the event, relative to other events in the same pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var relativeTime: TimeInterval { get set }
```

## Discussion

A [`relativeTime`](../chhapticparametercurve/relativetime.md) of zero indicates immediate playback. Another haptic event starting one second later would have a [`relativeTime`](relativetime.md) of `1`.

## See Also

### Configuring Haptic Events

- [`eventParameters`](eventparameters.md) — An array of event parameters, possibly empty.
- [`CHHapticEvent.ParameterID`](parameterid.md) — An identifier for an event parameter.
- [`duration`](duration.md) — The duration of the haptic event.
