---
title: "AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions"
path: /documentation/avfoundation/avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct
kind: struct
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions

*Structure*

A structure that defines the conditions in which to restrict camera switching.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
struct PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions
```

## Overview

Use these constants to control the conditions that allow fallback camera selection when you set the value of the [`primaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.property.md) property to [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.restricted`](primaryconstituentdeviceswitchingbehavior-swift.enum/restricted.md).

When triggered by one or more enabled conditions, fallback camera switching waits for exposure and focus to stabilize before deciding which camera to use as the primary constituent device.

Whenever [`videoZoomChanged`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged.md) isn’t included in the restricted switching behavior conditions, [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.restricted`](primaryconstituentdeviceswitchingbehavior-swift.enum/restricted.md) still allows camera selection when a change in video zoom factor makes a camera eligible or ineligible for selection as the [`activePrimaryConstituent`](activeprimaryconstituent.md).

When the video zoom factor decreases to below the switch-over zoom factor of the active primary constituent device, the system selects a different camera to satisfy the requested zoom factor.

When the video zoom factor increases and crosses a camera’s switch-over zoom factor, this camera becomes eligible to set as the [`activePrimaryConstituent`](activeprimaryconstituent.md). If exposure and focus allow, this camera then becomes the new active primary constituent device. Similar to the [`videoZoomChanged`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged.md) this also waits for exposure and focus to stabilize. Otherwise the [`activePrimaryConstituent`](activeprimaryconstituent.md) remains unchanged.

## Topics

### Switching behavior conditions

- [`exposureModeChanged`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/exposuremodechanged.md) — Restrict switching to a fallback camera only when the device’s exposure mode changes.
- [`focusModeChanged`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/focusmodechanged.md) — Restrict switching to a fallback camera only when the device’s focus mode changes.
- [`videoZoomChanged`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/videozoomchanged.md) — Restrict switching to a fallback camera only when the device’s video zoom changes.

### Initializers

- [`init(rawValue:)`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct/init(rawvalue_)~856649.md) — Creates a switching behavior condition with an unsigned integer value.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Restricting camera switching

- [`setPrimaryConstituentDeviceSwitchingBehavior(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehavior(__restrictedswitchingbehaviorconditions_)~867bae.md) — Sets the switching behavior of the primary constituent device.
- [`primaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.property.md) — The switching behavior for the primary constituent device.
- [`primaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.property.md) — The conditions that restrict the primary constituent device’s switching behavior.
- [`activePrimaryConstituentDeviceSwitchingBehavior`](activeprimaryconstituentdeviceswitchingbehavior.md) — The switching behavior of the active constituent device.
- [`activePrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](activeprimaryconstituentdevicerestrictedswitchingbehaviorconditions.md) — The conditions that restrict camera switching behavior for the active primary constituent device.
- [`activePrimaryConstituent`](activeprimaryconstituent.md) — A virtual device’s active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.enum.md) — Constants that control when to allow a virtual device to switch its active primary constituent device.
- [`supportedFallbackPrimaryConstituentDevices`](supportedfallbackprimaryconstituentdevices.md) — The constituent devices available to select as a fallback for a longer focal length primary constituent device.
- [`fallbackPrimaryConstituentDevices`](fallbackprimaryconstituentdevices.md) — The fallback devices to use when a constituent device with a longer focal length becomes limited by its light sensitivity or minimum focus distance.
