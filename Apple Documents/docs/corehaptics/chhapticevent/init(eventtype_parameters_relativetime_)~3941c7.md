---
title: "init(eventType:parameters:relativeTime:)"
path: /documentation/corehaptics/chhapticevent/init(eventtype:parameters:relativetime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/init(eventtype:parameters:relativetime:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(eventType:parameters:relativeTime:)

*Initializer*

Initializes a haptic event of the specified type, parameters, and start time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(eventType type: CHHapticEvent.EventType, parameters eventParams: [CHHapticEventParameter], relativeTime time: TimeInterval)
```

## Parameters

- `type`: The type of the haptic event: transient or continuous.
- `eventParams`: An array of event parameters to characterize the haptic event.
- `time`: The start time of the haptic event, in seconds.

## See Also

### Creating Haptic Events

- [`init(audioResourceID:parameters:relativeTime:)`](init(audioresourceid_parameters_relativetime_)~2b4197.md) — Initializes a haptic event from a previously loaded audio resource, specifying event parameters and start time.
- [`init(audioResourceID:parameters:relativeTime:duration:)`](init(audioresourceid_parameters_relativetime_duration_)~1e2022.md) — Initializes a haptic event from a previously loaded audio resource, specifying event parameters, start time, and duration.
- [`init(eventType:parameters:relativeTime:duration:)`](init(eventtype_parameters_relativetime_duration_)~f23911.md) — Initializes a haptic event of the specified type, parameters, start time, and duration.
