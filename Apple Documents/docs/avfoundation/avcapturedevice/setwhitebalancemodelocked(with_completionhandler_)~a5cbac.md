---
title: "setWhiteBalanceModeLocked(with:completionHandler:)"
path: /documentation/avfoundation/avcapturedevice/setwhitebalancemodelocked(with:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setwhitebalancemodelocked(with:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# setWhiteBalanceModeLocked(with:completionHandler:)

*Instance Method*

Sets the white balance to locked mode with the specified white balance gains.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
func setWhiteBalanceModeLocked(with whiteBalanceGains: AVCaptureDevice.WhiteBalanceGains, completionHandler handler: (@Sendable (CMTime) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS*

```swift
func setWhiteBalanceModeLocked(with whiteBalanceGains: AVCaptureDevice.WhiteBalanceGains) async -> CMTime
```
*Platforms: iOS, iPadOS, Mac Catalyst, tvOS*

## Parameters

- `whiteBalanceGains`: The white balance gains to set. Pass a value of [`currentWhiteBalanceGains`](currentwhitebalancegains.md) to leave the current white balance unchanged.
- `handler`: A callback the system invokes when the adjustment to the white balance is complete and the [`whiteBalanceMode`](whitebalancemode-swift.property.md) set to a locked state. If you call this method multiple times, the system calls the completion handlers in FIFO order.

  The system passes a time value that matches that of the first buffer to which its applied all settings. It synchronizes the timestamp to the device clock, and you must convert the timestamp to the [`synchronizationClock`](../avcapturesession/synchronizationclock.md) prior to comparison with the timestamps of buffers delivered through an [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md).

  You can pass `nil` for this parameter if you don’t require this information.

## Discussion

Each channel in the white balance gains structure supports values between `1.0` and [`maxWhiteBalanceGain`](maxwhitebalancegain.md). Setting a channel value outside this range generates an exception.

The system normalizes gain values to the minimum channel value to avoid brightness changes (for example, `R:2 G:2 B:4` normalizes to `R:1 G:1 B:2`).

Before changing the value the white balance gains, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

## Topics

### White balance constants

- [`currentWhiteBalanceGains`](currentwhitebalancegains.md) — A special constant representing the current white balance setting.

## See Also

### Setting white balance manually

- [`isLockingWhiteBalanceWithCustomDeviceGainsSupported`](islockingwhitebalancewithcustomdevicegainssupported.md) — A Boolean value that indicates whether the device supports locking white balance to specific gain values.
- [`setWhiteBalanceModeLocked(whiteBalanceTemperatureAndTintValues:handler:)`](setwhitebalancemodelocked(whitebalancetemperatureandtintvalues_handler_)~06a404.md) — Sets white balance to locked mode with explicit temperature and tint values.
