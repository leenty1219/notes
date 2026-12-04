---
title: "CMErrorMotionActivityNotAvailable"
path: /documentation/coremotion/cmerrormotionactivitynotavailable
url: https://developer.apple.com/documentation/coremotion/cmerrormotionactivitynotavailable
kind: var
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMErrorMotionActivityNotAvailable

*Global Variable*

Motion activity support isn’t available on the current device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var CMErrorMotionActivityNotAvailable: CMError { get }
```

## See Also

### Errors

- [`CMErrorDeviceRequiresMovement`](cmerrordevicerequiresmovement.md) — The device must move for a sampling of motion data to occur.
- [`CMErrorInvalidAction`](cmerrorinvalidaction.md) — The specified action is invalid.
- [`CMErrorInvalidParameter`](cmerrorinvalidparameter.md) — The specified parameter is invalid.
- [`CMErrorMotionActivityNotAuthorized`](cmerrormotionactivitynotauthorized.md) — The app isn’t currently authorized to use motion activity support.
- [`CMErrorMotionActivityNotEntitled`](cmerrormotionactivitynotentitled.md) — The app is missing an entitlement for the requested activity.
- [`CMErrorNilData`](cmerrornildata.md) — Core Motion didn’t return any data.
- [`CMErrorNULL`](cmerrornull.md) — No error occurred.
- [`CMErrorNotAuthorized`](cmerrornotauthorized.md) — The app isn’t authorized to use the Core Motion framework.
- [`CMErrorNotAvailable`](cmerrornotavailable.md) — The requested service isn’t available on this device.
- [`CMErrorNotEntitled`](cmerrornotentitled.md) — The app is missing a required entitlement.
- [`CMErrorSize`](cmerrorsize.md) — The data is the incorrect size.
- [`CMErrorTrueNorthNotAvailable`](cmerrortruenorthnotavailable.md) — True north isn’t available on this device.
- [`CMErrorUnknown`](cmerrorunknown.md) — An unknown error occurred.
