---
title: "init(audioResourceID:parameters:relativeTime:)"
path: /documentation/corehaptics/chhapticevent/init(audioresourceid:parameters:relativetime:)
url: https://developer.apple.com/documentation/corehaptics/chhapticevent/init(audioresourceid:parameters:relativetime:)
kind: init
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# init(audioResourceID:parameters:relativeTime:)

*Initializer*

Initializes a haptic event from a previously loaded audio resource, specifying event parameters and start time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
init(audioResourceID resID: CHHapticAudioResourceID, parameters eventParams: [CHHapticEventParameter], relativeTime time: TimeInterval)
```

## Parameters

- `resID`: The resource ID of the accompanying audio signal.
- `eventParams`: An array of event parameters to characterize the audio event.
- `time`: The start time of the audio event, in seconds.

## Discussion

To register an audio resource, call the [`CHHapticEngine`](../chhapticengine.md) object’s [`registerAudioResource(_:options:)`](../chhapticengine/registeraudioresource(__options_)~ba4c02.md) method.

## See Also

### Creating Haptic Events

- [`init(audioResourceID:parameters:relativeTime:duration:)`](init(audioresourceid_parameters_relativetime_duration_)~1e2022.md) — Initializes a haptic event from a previously loaded audio resource, specifying event parameters, start time, and duration.
- [`init(eventType:parameters:relativeTime:)`](init(eventtype_parameters_relativetime_)~3941c7.md) — Initializes a haptic event of the specified type, parameters, and start time.
- [`init(eventType:parameters:relativeTime:duration:)`](init(eventtype_parameters_relativetime_duration_)~f23911.md) — Initializes a haptic event of the specified type, parameters, start time, and duration.
