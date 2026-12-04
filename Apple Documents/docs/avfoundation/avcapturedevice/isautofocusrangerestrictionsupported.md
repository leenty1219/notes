---
title: "isAutoFocusRangeRestrictionSupported"
path: /documentation/avfoundation/avcapturedevice/isautofocusrangerestrictionsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/isautofocusrangerestrictionsupported
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isAutoFocusRangeRestrictionSupported

*Instance Property*

A Boolean value that indicates whether the device supports focus range restrictions.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isAutoFocusRangeRestrictionSupported: Bool { get }
```

## Discussion

Focus range restriction is available only on compatible devices. If this property’s value is [`false`](../../swift/false.md), setting the value of [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) raises an exception.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`focusMode`](focusmode-swift.property.md) — The capture device’s focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusSupported`](issmoothautofocussupported.md) — A Boolean value that indicates whether the device supports smooth autofocus.
- [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) — A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`automaticallyAdjustsFaceDrivenAutoFocusEnabled`](automaticallyadjustsfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
- [`AVCaptureDevice.AutoFocusRangeRestriction`](autofocusrangerestriction-swift.enum.md) — Constants to specify the autofocus range of a capture device.
