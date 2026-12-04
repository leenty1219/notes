---
title: "HKPredicateKeyPathCount"
path: /documentation/healthkit/hkpredicatekeypathcount
url: https://developer.apple.com/documentation/healthkit/hkpredicatekeypathcount
kind: var
module: HealthKit
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# HKPredicateKeyPathCount

*Global Variable*

A key path for the sample’s count.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let HKPredicateKeyPathCount: String
```

## Discussion

Use this constant whenever you want to include a sample’s quantity in a predicate format string. Add a `%K` placeholder to the format string, and then pass this constant as an argument.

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
- [`GAD7`](hkscoredassessmenttypeidentifier/gad7.md)
- [`PHQ9`](hkscoredassessmenttypeidentifier/phq9.md)
- [`HKSourceRevisionAnyOperatingSystem`](hksourcerevisionanyoperatingsystem.md) — A constant that matches any operating system.
- [`HKSourceRevisionAnyProductType`](hksourcerevisionanyproducttype.md) — A constant that matches any product type.
