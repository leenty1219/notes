---
title: "eventParameters"
path: /documentation/corehaptics/chhapticevent/eventparameters
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/eventparameters
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# eventParameters

*Instance Property*

An array of event parameters, possibly empty.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var eventParameters: [CHHapticEventParameter] { get }
```

## See Also

### Configuring Haptic Events

- [`CHHapticEvent.ParameterID`](parameterid.md) — An identifier for an event parameter.
- [`relativeTime`](relativetime.md) — The start time of the event, relative to other events in the same pattern.
- [`duration`](duration.md) — The duration of the haptic event.
