---
title: "isLockingWhiteBalanceWithCustomDeviceGainsSupported"
path: /documentation/avfoundation/avcapturedevice/islockingwhitebalancewithcustomdevicegainssupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/islockingwhitebalancewithcustomdevicegainssupported
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isLockingWhiteBalanceWithCustomDeviceGainsSupported

*Instance Property*

A Boolean value that indicates whether the device supports locking white balance to specific gain values.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isLockingWhiteBalanceWithCustomDeviceGainsSupported: Bool { get }
```

## Discussion

If the value is [`false`](../../swift/false.md), calling the [`setWhiteBalanceModeLocked(with:completionHandler:)`](setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md) method with a white balance gains value other than [`currentWhiteBalanceGains`](currentwhitebalancegains.md) throws an exception.

## See Also

### Setting white balance manually

- [`setWhiteBalanceModeLocked(with:completionHandler:)`](setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md) — Sets the white balance to locked mode with the specified white balance gains.
- [`setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues:handler:)`](setwhitebalancemodelocked(whitebalancetemperatureandtintvalues_handler_)~06a404.md) — Sets white balance to locked mode with explicit temperature and tint values.
