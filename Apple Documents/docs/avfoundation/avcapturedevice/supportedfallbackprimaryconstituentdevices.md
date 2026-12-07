---
title: "supportedFallbackPrimaryConstituentDevices"
path: /documentation/avfoundation/avcapturedevice/supportedfallbackprimaryconstituentdevices
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/supportedfallbackprimaryconstituentdevices
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# supportedFallbackPrimaryConstituentDevices

*Instance Property*

The constituent devices available to select as a fallback for a longer focal length primary constituent device.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var supportedFallbackPrimaryConstituentDevices: [AVCaptureDevice] { get }
```

## Discussion

The value of this property doesn’t change for a particular virtual device, and is `nil` for nonvirtual devices.

## See Also

### Restricting camera switching

- [`setPrimaryConstituentDeviceSwitchingBehavior(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehavior(__restrictedswitchingbehaviorconditions_)~867bae.md) — Sets the switching behavior of the primary constituent device.
- [`primaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.property.md) — The switching behavior for the primary constituent device.
- [`primaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.property.md) — The conditions that restrict the primary constituent device’s switching behavior.
- [`activePrimaryConstituentDeviceSwitchingBehavior`](activeprimaryconstituentdeviceswitchingbehavior.md) — The switching behavior of the active constituent device.
- [`activePrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](activeprimaryconstituentdevicerestrictedswitchingbehaviorconditions.md) — The conditions that restrict camera switching behavior for the active primary constituent device.
- [`activePrimaryConstituent`](activeprimaryconstituent.md) — A virtual device’s active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.enum.md) — Constants that control when to allow a virtual device to switch its active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct.md) — A structure that defines the conditions in which to restrict camera switching.
- [`fallbackPrimaryConstituentDevices`](fallbackprimaryconstituentdevices.md) — The fallback devices to use when a constituent device with a longer focal length becomes limited by its light sensitivity or minimum focus distance.
