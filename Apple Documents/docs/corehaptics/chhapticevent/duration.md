---
title: "duration"
path: /documentation/corehaptics/chhapticevent/duration
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/duration
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# duration

*Instance Property*

The duration of the haptic event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var duration: TimeInterval { get set }
```

## Discussion

The maximum duration of a continuous haptic event is 30 seconds.

## See Also

### Configuring Haptic Events

- [`eventParameters`](eventparameters.md) — An array of event parameters, possibly empty.
- [`CHHapticEvent.ParameterID`](parameterid.md) — An identifier for an event parameter.
- [`relativeTime`](relativetime.md) — The start time of the event, relative to other events in the same pattern.
