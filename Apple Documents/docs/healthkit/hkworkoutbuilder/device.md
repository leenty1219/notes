---
title: "device"
path: /documentation/healthkit/hkworkoutbuilder/device
url: https://developer.apple.com/documentation/healthkit/hkworkoutbuilder/device
kind: property
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+"
---

# device

*Instance Property*

The device associated with the workout.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS, visionOS 1.0+, watchOS 5.0+

```swift
@NSCopying var device: HKDevice? { get }
```

## See Also

### Creating the builder

- [`init(healthStore:configuration:device:)`](init(healthstore_configuration_device_)~645b55.md) — Returns a new workout builder object that is not connected to a workout session or other data source.
- [`workoutConfiguration`](workoutconfiguration.md) — The configuration information for the workout.
