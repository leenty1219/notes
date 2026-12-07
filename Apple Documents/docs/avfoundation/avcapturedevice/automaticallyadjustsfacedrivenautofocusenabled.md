---
title: "automaticallyAdjustsFaceDrivenAutoFocusEnabled"
path: /documentation/avfoundation/avcapturedevice/automaticallyadjustsfacedrivenautofocusenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/automaticallyadjustsfacedrivenautofocusenabled
kind: property
module: AVFoundation
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, tvOS 17.0+"
---

# automaticallyAdjustsFaceDrivenAutoFocusEnabled

*Instance Property*

A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, tvOS 17.0+

```swift
var automaticallyAdjustsFaceDrivenAutoFocusEnabled: Bool { get set }
```

## Discussion

The value of this property defaults to [`true`](../../swift/true.md) for devices that support auto focus. If your app requires explicitly setting the state of [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md), set this value to [`false`](../../swift/false.md).

To set this property value, you must call the device’s [`lockForConfiguration()`](lockforconfiguration().md) method to obtain exclusive access to configure it. Otherwise, attempting to set a value raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`focusMode`](focusmode-swift.property.md) — The capture device’s focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusSupported`](issmoothautofocussupported.md) — A Boolean value that indicates whether the device supports smooth autofocus.
- [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) — A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`isAutoFocusRangeRestrictionSupported`](isautofocusrangerestrictionsupported.md) — A Boolean value that indicates whether the device supports focus range restrictions.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
- [`AVCaptureDevice.AutoFocusRangeRestriction`](autofocusrangerestriction-swift.enum.md) — Constants to specify the autofocus range of a capture device.
