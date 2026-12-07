---
title: "isPedometerEventTrackingAvailable()"
path: /documentation/coremotion/cmpedometer/ispedometereventtrackingavailable()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/ispedometereventtrackingavailable()
kind: method
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+"
---

# isPedometerEventTrackingAvailable()

*Type Method*

Returns a Boolean value indicating whether pedometer events are available on the current device.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, watchOS 3.0+

```swift
class func isPedometerEventTrackingAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if pedometer events are available or [`false`](../../swift/false.md) if they are not.

## See Also

### Determining Pedometer Availability

- [`isStepCountingAvailable()`](isstepcountingavailable().md) — Returns a Boolean value indicating whether step counting is available on the current device.
- [`isDistanceAvailable()`](isdistanceavailable().md) — Returns a Boolean value indicating whether distance estimation is available on the current device.
- [`isFloorCountingAvailable()`](isfloorcountingavailable().md) — Returns a Boolean value indicating whether floor counting is available on the current device.
- [`isPaceAvailable()`](ispaceavailable().md) — Returns a Boolean value indicating whether pace information is available on the current device.
- [`isCadenceAvailable()`](iscadenceavailable().md) — Returns a Boolean value indicating whether cadence information is available on the current device.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to gather pedometer data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
