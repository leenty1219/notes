---
title: "authorizationStatus()"
path: /documentation/coremotion/cmpedometer/authorizationstatus()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/authorizationstatus()
kind: method
module: Core Motion
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+"
---

# authorizationStatus()

*Type Method*

Returns a value indicating whether the app is authorized to gather pedometer data.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, watchOS 4.0+

```swift
class func authorizationStatus() -> CMAuthorizationStatus
```

## See Also

### Determining Pedometer Availability

- [`isStepCountingAvailable()`](isstepcountingavailable().md) — Returns a Boolean value indicating whether step counting is available on the current device.
- [`isDistanceAvailable()`](isdistanceavailable().md) — Returns a Boolean value indicating whether distance estimation is available on the current device.
- [`isFloorCountingAvailable()`](isfloorcountingavailable().md) — Returns a Boolean value indicating whether floor counting is available on the current device.
- [`isPaceAvailable()`](ispaceavailable().md) — Returns a Boolean value indicating whether pace information is available on the current device.
- [`isCadenceAvailable()`](iscadenceavailable().md) — Returns a Boolean value indicating whether cadence information is available on the current device.
- [`isPedometerEventTrackingAvailable()`](ispedometereventtrackingavailable().md) — Returns a Boolean value indicating whether pedometer events are available on the current device.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
