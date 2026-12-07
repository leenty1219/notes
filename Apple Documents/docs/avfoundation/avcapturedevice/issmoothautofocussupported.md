---
title: "isSmoothAutoFocusSupported"
path: /documentation/avfoundation/avcapturedevice/issmoothautofocussupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/issmoothautofocussupported
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isSmoothAutoFocusSupported

*Instance Property*

A Boolean value that indicates whether the device supports smooth autofocus.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isSmoothAutoFocusSupported: Bool { get }
```

## Discussion

The smooth focusing mode is available only on compatible devices. If this property’s value is [`false`](../../swift/false.md), setting the value of [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) to [`true`](../../swift/true.md) raises an exception.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`focusMode`](focusmode-swift.property.md) — The capture device’s focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) — A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`automaticallyAdjustsFaceDrivenAutoFocusEnabled`](automaticallyadjustsfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.
- [`isAutoFocusRangeRestrictionSupported`](isautofocusrangerestrictionsupported.md) — A Boolean value that indicates whether the device supports focus range restrictions.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
- [`AVCaptureDevice.AutoFocusRangeRestriction`](autofocusrangerestriction-swift.enum.md) — Constants to specify the autofocus range of a capture device.
