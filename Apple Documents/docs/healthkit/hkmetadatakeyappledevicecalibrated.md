---
title: "HKMetadataKeyAppleDeviceCalibrated"
path: /documentation/healthkit/hkmetadatakeyappledevicecalibrated
url: https://developer.apple.com/documentation/healthkit/hkmetadatakeyappledevicecalibrated
kind: var
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKMetadataKeyAppleDeviceCalibrated

*Global Variable*

The key for metadata indicating whether the system had data from a sufficient amount of calibrated sensors when recording the sample.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
let HKMetadataKeyAppleDeviceCalibrated: String
```

## Discussion

This key takes a Boolean value. If it’s [`true`](../swift/true.md), the system has enough high-quality data to make an accurate estimate. If it’s [`false`](../swift/false.md), the system provides an estimate based on data that may be less accurate.

The key is read-only.

## See Also

### Device Information Keys

- [`HKMetadataKeyDeviceSerialNumber`](hkmetadatakeydeviceserialnumber.md) — The key for the serial number of the device that generated the data.
- [`HKMetadataKeyUDIDeviceIdentifier`](hkmetadatakeyudideviceidentifier.md) — The device identifier portion of a device’s UDI (unique device identifier).
- [`HKMetadataKeyUDIProductionIdentifier`](hkmetadatakeyudiproductionidentifier.md) — The production identifier portion of a device’s UDI (unique device identifier).
- [`HKMetadataKeyDigitalSignature`](hkmetadatakeydigitalsignature.md) — A digital signature that can be used to validate the origin of the HealthKit object.
- [`HKMetadataKeyDeviceName`](hkmetadatakeydevicename.md) — The name of the device that took this reading.
- [`HKMetadataKeyDeviceManufacturerName`](hkmetadatakeydevicemanufacturername.md) — The name of the manufacturer of the device that took this reading.
- [`HKMetadataKeyDevicePlacementSide`](hkmetadatakeydeviceplacementside.md) — The key for metadata indicating the placement of the device that measured a sample.
- [`HKDevicePlacementSide`](hkdeviceplacementside.md) — Values that indicate the placement of the device that measured a sample.
