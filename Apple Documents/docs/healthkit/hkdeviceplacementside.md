---
title: "HKDevicePlacementSide"
path: /documentation/healthkit/hkdeviceplacementside
url: https://developer.apple.com/documentation/healthkit/hkdeviceplacementside
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKDevicePlacementSide

*Enumeration*

Values that indicate the placement of the device that measured a sample.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum HKDevicePlacementSide
```

## Topics

### Placements

- [`HKDevicePlacementSide.central`](hkdeviceplacementside/central.md) — A device predominately located near the center of the body.
- [`HKDevicePlacementSide.left`](hkdeviceplacementside/left.md) — A device predominately located on the left side.
- [`HKDevicePlacementSide.right`](hkdeviceplacementside/right.md) — A device predominately located on the right side.
- [`HKDevicePlacementSide.unknown`](hkdeviceplacementside/unknown.md) — The system couldn’t determine the device’s placement.

### Initializers

- [`init(rawValue:)`](hkdeviceplacementside/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Device Information Keys

- [`HKMetadataKeyDeviceSerialNumber`](hkmetadatakeydeviceserialnumber.md) — The key for the serial number of the device that generated the data.
- [`HKMetadataKeyUDIDeviceIdentifier`](hkmetadatakeyudideviceidentifier.md) — The device identifier portion of a device’s UDI (unique device identifier).
- [`HKMetadataKeyUDIProductionIdentifier`](hkmetadatakeyudiproductionidentifier.md) — The production identifier portion of a device’s UDI (unique device identifier).
- [`HKMetadataKeyDigitalSignature`](hkmetadatakeydigitalsignature.md) — A digital signature that can be used to validate the origin of the HealthKit object.
- [`HKMetadataKeyDeviceName`](hkmetadatakeydevicename.md) — The name of the device that took this reading.
- [`HKMetadataKeyDeviceManufacturerName`](hkmetadatakeydevicemanufacturername.md) — The name of the manufacturer of the device that took this reading.
- [`HKMetadataKeyDevicePlacementSide`](hkmetadatakeydeviceplacementside.md) — The key for metadata indicating the placement of the device that measured a sample.
- [`HKMetadataKeyAppleDeviceCalibrated`](hkmetadatakeyappledevicecalibrated.md) — The key for metadata indicating whether the system had data from a sufficient amount of calibrated sensors when recording the sample.
