---
title: "CMError"
path: /documentation/coremotion/cmerror
url: https://developer.apple.com/documentation/coremotion/cmerror
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMError

*Structure*

Defines motion errors.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMError
```

## Topics

### Errors

- [`CMErrorDeviceRequiresMovement`](cmerrordevicerequiresmovement.md) — The device must move for a sampling of motion data to occur.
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

### Initializers

- [`init(_:)`](cmerror/init(__)~00a2b9.md)
- [`init(rawValue:)`](cmerror/init(rawvalue_)~856649.md)

### Instance Properties

- [`rawValue`](cmerror/rawvalue.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Understanding Errors

- [`CMErrorDomain`](cmerrordomain.md) — The error domain for Core Motion.
