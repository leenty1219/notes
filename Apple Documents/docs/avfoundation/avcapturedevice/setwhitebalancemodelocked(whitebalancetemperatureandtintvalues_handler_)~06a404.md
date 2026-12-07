---
title: "setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues:handler:)"
path: /documentation/avfoundation/avcapturedevice/setwhitebalancemodelocked(whitebalancetemperatureandtintvalues:handler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setwhitebalancemodelocked(whitebalancetemperatureandtintvalues:handler:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+"
---

# setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues:handler:)

*Instance Method*

Sets white balance to locked mode with explicit temperature and tint values.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, tvOS 26.0+

```swift
func setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues: AVCaptureDevice.WhiteBalanceTemperatureAndTintValues, handler: ((CMTime) -> Void)? = nil)
```

## Parameters

- `whiteBalanceTemperatureAndTintValues`: The white balance temperature and tint values, as computed from [`temperatureAndTintValues(for:)`](temperatureandtintvalues(for_)~fd6171.md) method, [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) presets or manual input.
- `handler`: A block to be called when white balance values have been set to the values specified and [`whiteBalanceMode`](whitebalancemode-swift.property.md) is set to `AVCaptureWhiteBalanceModeLocked`. If [`setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues:handler:)`](setwhitebalancemodelocked(whitebalancetemperatureandtintvalues_handler_)~06a404.md) is called multiple times, the completion handlers are called in FIFO order. The block receives a timestamp which matches that of the first buffer to which all settings have been applied. Note that the timestamp is synchronized to the device clock, and thus must be converted to the [`synchronizationClock`](../avcapturesession/synchronizationclock.md) prior to comparison with the timestamps of buffers delivered via an [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md). This parameter may be `nil` if synchronization is not required.

## Discussion

This method takes a [`AVCaptureDevice.WhiteBalanceTemperatureAndTintValues`](whitebalancetemperatureandtintvalues.md) struct and applies the appropriate [`AVCaptureDevice.WhiteBalanceGains`](whitebalancegains.md). This method throws an `NSRangeException` if any of the values are set to an unsupported level. This method throws an `NSGenericException` if called without first obtaining exclusive access to the device using [`lockForConfiguration()`](lockforconfiguration().md).

## See Also

### Setting white balance manually

- [`isLockingWhiteBalanceWithCustomDeviceGainsSupported`](islockingwhitebalancewithcustomdevicegainssupported.md) — A Boolean value that indicates whether the device supports locking white balance to specific gain values.
- [`setWhiteBalanceModeLocked(with:completionHandler:)`](setwhitebalancemodelocked(with_completionhandler_)~a5cbac.md) — Sets the white balance to locked mode with the specified white balance gains.
