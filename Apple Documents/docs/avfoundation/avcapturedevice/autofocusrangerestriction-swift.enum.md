---
title: "AVCaptureDevice.AutoFocusRangeRestriction"
path: /documentation/avfoundation/avcapturedevice/autofocusrangerestriction-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/autofocusrangerestriction-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# AVCaptureDevice.AutoFocusRangeRestriction

*Enumeration*

Constants to specify the autofocus range of a capture device.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
enum AutoFocusRangeRestriction
```

## Overview

If you expect to focus primarily on near or far objects, you can use the [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) property to provide a hint to the focusing system. This approach makes autofocus faster, more power efficient, and less error prone. A restriction prioritizes focusing at distances in the specified range, but doesn’t prevent focusing elsewhere if the device finds no focus point within that range.

## Topics

### Constants

- [`AVCaptureDevice.AutoFocusRangeRestriction.none`](autofocusrangerestriction-swift.enum/none.md) — The device attempts to focus on objects at any range.
- [`AVCaptureDevice.AutoFocusRangeRestriction.near`](autofocusrangerestriction-swift.enum/near.md) — The device primarily attempts to focus on subjects near the camera.
- [`AVCaptureDevice.AutoFocusRangeRestriction.far`](autofocusrangerestriction-swift.enum/far.md) — The device primarily attempts to focus on subjects far away from the camera.

### Initializers

- [`init(rawValue:)`](autofocusrangerestriction-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring automatic focus

- [`isFocusModeSupported(_:)`](isfocusmodesupported(__)~ad617b.md) — Returns a Boolean value that indicates whether the device supports the specified focus mode.
- [`focusMode`](focusmode-swift.property.md) — The capture device’s focus mode.
- [`AVCaptureDevice.FocusMode`](focusmode-swift.enum.md) — Constants to specify the focus mode of a capture device.
- [`isSmoothAutoFocusSupported`](issmoothautofocussupported.md) — A Boolean value that indicates whether the device supports smooth autofocus.
- [`isSmoothAutoFocusEnabled`](issmoothautofocusenabled.md) — A Boolean value that indicates whether smooth autofocus is in an enabled state on the device.
- [`isFaceDrivenAutoFocusEnabled`](isfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device has face-driven autofocus enabled.
- [`automaticallyAdjustsFaceDrivenAutoFocusEnabled`](automaticallyadjustsfacedrivenautofocusenabled.md) — A Boolean value that indicates whether the device automatically adjusts face-driven autofocus.
- [`isAutoFocusRangeRestrictionSupported`](isautofocusrangerestrictionsupported.md) — A Boolean value that indicates whether the device supports focus range restrictions.
- [`autoFocusRangeRestriction`](autofocusrangerestriction-swift.property.md) — A value that controls the allowable range for automatic focusing.
