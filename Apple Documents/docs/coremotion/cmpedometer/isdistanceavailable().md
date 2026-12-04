---
title: "isDistanceAvailable()"
path: /documentation/coremotion/cmpedometer/isdistanceavailable()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/isdistanceavailable()
kind: method
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# isDistanceAvailable()

*Type Method*

Returns a Boolean value indicating whether distance estimation is available on the current device.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
class func isDistanceAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if distance estimation is available or [`false`](../../swift/false.md) if it is not.

## Discussion

Distance estimation indicates the ability to use step information to supply the approximate distance traveled by the user. This capability is not supported on all devices.

## See Also

### Determining Pedometer Availability

- [`isStepCountingAvailable()`](isstepcountingavailable().md) — Returns a Boolean value indicating whether step counting is available on the current device.
- [`isFloorCountingAvailable()`](isfloorcountingavailable().md) — Returns a Boolean value indicating whether floor counting is available on the current device.
- [`isPaceAvailable()`](ispaceavailable().md) — Returns a Boolean value indicating whether pace information is available on the current device.
- [`isCadenceAvailable()`](iscadenceavailable().md) — Returns a Boolean value indicating whether cadence information is available on the current device.
- [`isPedometerEventTrackingAvailable()`](ispedometereventtrackingavailable().md) — Returns a Boolean value indicating whether pedometer events are available on the current device.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to gather pedometer data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
