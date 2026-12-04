---
title: "isSmoothAutoFocusEnabled"
path: /documentation/avfoundation/avcapturedevice/issmoothautofocusenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/issmoothautofocusenabled
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isSmoothAutoFocusEnabled

*Instance Property*

A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isSmoothAutoFocusEnabled: Bool { get set }
```

## Discussion

On capable devices, you can enable a focusing mode in which the camera makes lens movements more slowly. This mode make focus transitions less visually intrusive, a behavior that you may want for video capture.

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`focusMode`](focusmode-swift.property.md) — The capture device’s focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusSupported`](issmoothautofocussupported.md) — A Boolean value that indicates whether the device supports smooth autofocus.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`automaticallyAdjustsFaceDrivenAutoFocusEnabled`](automaticallyadjustsfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.
- [`isAutoFocusRangeRestrictionSupported`](isautofocusrangerestrictionsupported.md) — A Boolean value that indicates whether the device supports focus range restrictions.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
- [`AVCaptureDevice.AutoFocusRangeRestriction`](autofocusrangerestriction-swift.enum.md) — Constants to specify the autofocus range of a capture device.
