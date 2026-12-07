---
title: "structuredLocation"
path: /documentation/eventkit/ekalarm/structuredlocation
url: https://developer.apple.com/documentation/eventkit/ekalarm/structuredlocation
kind: property
module: EventKit
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+"
---

# structuredLocation

*Instance Property*

The location to trigger an alarm.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.8+, visionOS 1.0+, watchOS 2.0+

```swift
@NSCopying var structuredLocation: EKStructuredLocation? { get set }
```

## Discussion

This property is used in conjunction with [`proximity`](proximity.md) to perform geofence-based triggering of reminders.

## See Also

### Setting GeoFence-based Alarms

- [`EKAlarmProximity`](../ekalarmproximity.md) — A value indicating whether an alarm is triggered by entering or exiting a region.
- [`proximity`](proximity.md) — A value indicating how a location-based alarm is triggered.
