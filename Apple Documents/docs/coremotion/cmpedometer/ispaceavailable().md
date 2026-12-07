---
title: "isPaceAvailable()"
path: /documentation/coremotion/cmpedometer/ispaceavailable()
url: https://developer.apple.com/documentation/coremotion/cmpedometer/ispaceavailable()
kind: method
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# isPaceAvailable()

*Type Method*

Returns a Boolean value indicating whether pace information is available on the current device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
class func isPaceAvailable() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if pace information is available or [`false`](../../swift/false.md) if it is not.

## Discussion

Pace measurement indicates the ability to determine the user’s pace in seconds per meter. This capability is not supported on all devices.

## See Also

### Determining Pedometer Availability

- [`isStepCountingAvailable()`](isstepcountingavailable().md) — Returns a Boolean value indicating whether step counting is available on the current device.
- [`isDistanceAvailable()`](isdistanceavailable().md) — Returns a Boolean value indicating whether distance estimation is available on the current device.
- [`isFloorCountingAvailable()`](isfloorcountingavailable().md) — Returns a Boolean value indicating whether floor counting is available on the current device.
- [`isCadenceAvailable()`](iscadenceavailable().md) — Returns a Boolean value indicating whether cadence information is available on the current device.
- [`isPedometerEventTrackingAvailable()`](ispedometereventtrackingavailable().md) — Returns a Boolean value indicating whether pedometer events are available on the current device.
- [`authorizationStatus()`](authorizationstatus().md) — Returns a value indicating whether the app is authorized to gather pedometer data.
- [`CMAuthorizationStatus`](../cmauthorizationstatus.md) — The authorization status for motion-related features.
