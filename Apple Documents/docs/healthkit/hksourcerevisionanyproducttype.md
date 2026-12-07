---
title: "HKSourceRevisionAnyProductType"
path: /documentation/healthkit/hksourcerevisionanyproducttype
url: https://developer.apple.com/documentation/healthkit/hksourcerevisionanyproducttype
kind: var
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# HKSourceRevisionAnyProductType

*Global Variable*

A constant that matches any product type.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
let HKSourceRevisionAnyProductType: String
```

## Discussion

When creating a predicate, use this constant to create a source revision object that matches all product types.

## See Also

### Variables

- [`bleedingAfterPregnancy`](hkcategorytypeidentifier/bleedingafterpregnancy.md) — A category type that records bleeding after pregnancy as a symptom.
- [`bleedingDuringPregnancy`](hkcategorytypeidentifier/bleedingduringpregnancy.md) — A category type that records bleeding during pregnancy as a symptom.
- [`sleepApneaEvent`](hkcategorytypeidentifier/sleepapneaevent.md)
- [`HKDevicePropertyKeyFirmwareVersion`](hkdevicepropertykeyfirmwareversion.md) — The device’s firmware version.
- [`HKDevicePropertyKeyHardwareVersion`](hkdevicepropertykeyhardwareversion.md) — The device’s hardware version.
- [`HKDevicePropertyKeyLocalIdentifier`](hkdevicepropertykeylocalidentifier.md) — A unique identifier for the device on the hardware running the app. For more information, see [`localIdentifier`](hkdevice/localidentifier.md).
- [`HKDevicePropertyKeyManufacturer`](hkdevicepropertykeymanufacturer.md) — The device’s manufacturer.
- [`HKDevicePropertyKeyModel`](hkdevicepropertykeymodel.md) — The device’s model.
- [`HKDevicePropertyKeyName`](hkdevicepropertykeyname.md) — The device’s name.
- [`HKDevicePropertyKeySoftwareVersion`](hkdevicepropertykeysoftwareversion.md) — The device’s software version.
- [`HKDevicePropertyKeyUDIDeviceIdentifier`](hkdevicepropertykeyudideviceidentifier.md) — The device’s UDI Device Identifier.
- [`HKPredicateKeyPathCount`](hkpredicatekeypathcount.md) — A key path for the sample’s count.
- [`GAD7`](hkscoredassessmenttypeidentifier/gad7.md)
- [`PHQ9`](hkscoredassessmenttypeidentifier/phq9.md)
- [`HKSourceRevisionAnyOperatingSystem`](hksourcerevisionanyoperatingsystem.md) — A constant that matches any operating system.
