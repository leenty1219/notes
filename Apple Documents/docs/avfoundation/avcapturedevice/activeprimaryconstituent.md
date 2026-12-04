---
title: "activePrimaryConstituent"
path: /documentation/avfoundation/avcapturedevice/activeprimaryconstituent
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/activeprimaryconstituent
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# activePrimaryConstituent

*Instance Property*

A virtual device’s active primary constituent device.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var activePrimaryConstituent: AVCaptureDevice? { get }
```

## Discussion

The primary constituent device may change when zoom, exposure, or focus changes. The value is `nil` for nonvirtual devices.

This property is key-value observable.

## See Also

### Restricting camera switching

- [`setPrimaryConstituentDeviceSwitchingBehavior(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehavior(__restrictedswitchingbehaviorconditions_)~867bae.md) — Sets the switching behavior of the primary constituent device.
- [`primaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.property.md) — The switching behavior for the primary constituent device.
- [`primaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.property.md) — The conditions that restrict the primary constituent device’s switching behavior.
- [`activePrimaryConstituentDeviceSwitchingBehavior`](activeprimaryconstituentdeviceswitchingbehavior.md) — The switching behavior of the active constituent device.
- [`activePrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](activeprimaryconstituentdevicerestrictedswitchingbehaviorconditions.md) — The conditions that restrict camera switching behavior for the active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.enum.md) — Constants that control when to allow a virtual device to switch its active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct.md) — A structure that defines the conditions in which to restrict camera switching.
- [`supportedFallbackPrimaryConstituentDevices`](supportedfallbackprimaryconstituentdevices.md) — The constituent devices available to select as a fallback for a longer focal length primary constituent device.
- [`fallbackPrimaryConstituentDevices`](fallbackprimaryconstituentdevices.md) — The fallback devices to use when a constituent device with a longer focal length becomes limited by its light sensitivity or minimum focus distance.
