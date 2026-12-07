---
title: "CMErrorDeviceRequiresMovement"
path: /documentation/coremotion/cmerrordevicerequiresmovement
url: https://developer.apple.com/documentation/coremotion/cmerrordevicerequiresmovement
kind: var
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMErrorDeviceRequiresMovement

*Global Variable*

The device must move for a sampling of motion data to occur.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var CMErrorDeviceRequiresMovement: CMError { get }
```

## See Also

### Errors

- [`CMErrorInvalidAction`](cmerrorinvalidaction.md) — The specified action is invalid.
- [`CMErrorInvalidParameter`](cmerrorinvalidparameter.md) — The specified parameter is invalid.
- [`CMErrorMotionActivityNotAuthorized`](cmerrormotionactivitynotauthorized.md) — The app isn’t currently authorized to use motion activity support.
- [`CMErrorMotionActivityNotAvailable`](cmerrormotionactivitynotavailable.md) — Motion activity support isn’t available on the current device.
- [`CMErrorMotionActivityNotEntitled`](cmerrormotionactivitynotentitled.md) — The app is missing an entitlement for the requested activity.
- [`CMErrorNilData`](cmerrornildata.md) — Core Motion didn’t return any data.
- [`CMErrorNULL`](cmerrornull.md) — No error occurred.
- [`CMErrorNotAuthorized`](cmerrornotauthorized.md) — The app isn’t authorized to use the Core Motion framework.
- [`CMErrorNotAvailable`](cmerrornotavailable.md) — The requested service isn’t available on this device.
- [`CMErrorNotEntitled`](cmerrornotentitled.md) — The app is missing a required entitlement.
- [`CMErrorSize`](cmerrorsize.md) — The data is the incorrect size.
- [`CMErrorTrueNorthNotAvailable`](cmerrortruenorthnotavailable.md) — True north isn’t available on this device.
- [`CMErrorUnknown`](cmerrorunknown.md) — An unknown error occurred.
