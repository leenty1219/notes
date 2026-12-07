---
title: "focusMode"
path: /documentation/avfoundation/avcapturedevice/focusmode-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/focusmode-swift.property
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# focusMode

*Instance Property*

The capture device’s focus mode.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var focusMode: AVCaptureDevice.FocusMode { get set }
```

## Discussion

Before changing the value of this property, you must call [`lockForConfiguration()`](lockforconfiguration().md) to acquire exclusive access to the device’s configuration properties. Otherwise, setting the value of this property raises an exception. When you finish configuring the device, call [`unlockForConfiguration()`](unlockforconfiguration().md) to release the lock and allow other devices to configure the settings.

This property is key-value observable.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusSupported`](issmoothautofocussupported.md) — A Boolean value that indicates whether the device supports smooth autofocus.
- [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) — A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`automaticallyAdjustsFaceDrivenAutoFocusEnabled`](automaticallyadjustsfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.
- [`isAutoFocusRangeRestrictionSupported`](isautofocusrangerestrictionsupported.md) — A Boolean value that indicates whether the device supports focus range restrictions.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
- [`AVCaptureDevice.AutoFocusRangeRestriction`](autofocusrangerestriction-swift.enum.md) — Constants to specify the autofocus range of a capture device.
