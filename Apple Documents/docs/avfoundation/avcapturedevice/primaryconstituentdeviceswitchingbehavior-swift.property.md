---
title: "primaryConstituentDeviceSwitchingBehavior"
path: /documentation/avfoundation/avcapturedevice/primaryconstituentdeviceswitchingbehavior-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/primaryconstituentdeviceswitchingbehavior-swift.property
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# primaryConstituentDeviceSwitchingBehavior

*Instance Property*

The switching behavior for the primary constituent device.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
var primaryConstituentDeviceSwitchingBehavior: AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior { get }
```

## Discussion

The default value of this property is [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.auto`](primaryconstituentdeviceswitchingbehavior-swift.enum/auto.md) for devices that support camera switching, and [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.unsupported`](primaryconstituentdeviceswitchingbehavior-swift.enum/unsupported.md) for those that don’t.

This property is key-value observable.

## See Also

### Restricting camera switching

- [`setPrimaryConstituentDeviceSwitchingBehavior(_:restrictedSwitchingBehaviorConditions:)`](setprimaryconstituentdeviceswitchingbehavior(__restrictedswitchingbehaviorconditions_)~867bae.md) — Sets the switching behavior of the primary constituent device.
- [`primaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.property.md) — The conditions that restrict the primary constituent device’s switching behavior.
- [`activePrimaryConstituentDeviceSwitchingBehavior`](activeprimaryconstituentdeviceswitchingbehavior.md) — The switching behavior of the active constituent device.
- [`activePrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](activeprimaryconstituentdevicerestrictedswitchingbehaviorconditions.md) — The conditions that restrict camera switching behavior for the active primary constituent device.
- [`activePrimaryConstituent`](activeprimaryconstituent.md) — A virtual device’s active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior`](primaryconstituentdeviceswitchingbehavior-swift.enum.md) — Constants that control when to allow a virtual device to switch its active primary constituent device.
- [`AVCaptureDevice.PrimaryConstituentDeviceRestrictedSwitchingBehaviorConditions`](primaryconstituentdevicerestrictedswitchingbehaviorconditions-swift.struct.md) — A structure that defines the conditions in which to restrict camera switching.
- [`supportedFallbackPrimaryConstituentDevices`](supportedfallbackprimaryconstituentdevices.md) — The constituent devices available to select as a fallback for a longer focal length primary constituent device.
- [`fallbackPrimaryConstituentDevices`](fallbackprimaryconstituentdevices.md) — The fallback devices to use when a constituent device with a longer focal length becomes limited by its light sensitivity or minimum focus distance.
