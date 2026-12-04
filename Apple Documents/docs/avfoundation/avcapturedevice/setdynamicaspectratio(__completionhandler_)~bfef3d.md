---
title: "setDynamicAspectRatio(_:completionHandler:)"
path: /documentation/avfoundation/avcapturedevice/setdynamicaspectratio(_:completionhandler:)
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/setdynamicaspectratio(_:completionhandler:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# setDynamicAspectRatio(_:completionHandler:)

*Instance Method*

Updates the dynamic aspect ratio of the device.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
func setDynamicAspectRatio(_ dynamicAspectRatio: AVCaptureDevice.AspectRatio, completionHandler handler: (@Sendable (CMTime, (any Error)?) -> Void)? = nil)
```
*Platforms: iOS, iPadOS, Mac Catalyst*

```swift
func setDynamicAspectRatio(_ dynamicAspectRatio: AVCaptureDevice.AspectRatio) async throws -> CMTime
```
*Platforms: iOS, iPadOS, Mac Catalyst*

## Parameters

- `dynamicAspectRatio`: The new [`AVCaptureDevice.AspectRatio`](aspectratio.md) the device should output.
- `handler`: A block called by the device when `dynamicAspectRatio` is set to the value specified. If you call [`setDynamicAspectRatio(_:completionHandler:)`](setdynamicaspectratio(__completionhandler_)~bfef3d.md) multiple times, the completion handlers are called in FIFO order. The block receives a timestamp which matches that of the first buffer to which all settings have been applied. Note that the timestamp is synchronized to the device clock, and thus must be converted to the [`synchronizationClock`](../avcapturesession/synchronizationclock.md) prior to comparison with the timestamps of buffers delivered via an [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md). You may pass `nil` for the `handler` parameter if you do not need to know when the operation completes.

## Discussion

This is the only way of setting [`dynamicAspectRatio`](dynamicaspectratio.md). This method throws an `NSInvalidArgumentException` if `dynamicAspectRatio` is not a supported aspect ratio found in the device’s activeFormat’s [`supportedDynamicAspectRatios`](format/supporteddynamicaspectratios.md). This method throws an `NSGenericException` if you call it without first obtaining exclusive access to the device using [`lockForConfiguration()`](lockforconfiguration().md).

## See Also

### Configuring dynamic aspect ratio

- [`AVCaptureDevice.AspectRatio`](aspectratio.md) — String constants describing the different video aspect ratios you can configure for a particular device.
- [`dynamicAspectRatio`](dynamicaspectratio.md) — A key-value observable property indicating the current aspect ratio for a device.
- [`dynamicDimensions`](dynamicdimensions.md) — A key-value observable property describing the output dimensions of the video buffer based on the device’s dynamic aspect ratio.
