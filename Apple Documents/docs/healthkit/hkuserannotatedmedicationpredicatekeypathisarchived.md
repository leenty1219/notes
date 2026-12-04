---
title: "HKUserAnnotatedMedicationPredicateKeyPathIsArchived"
path: /documentation/healthkit/hkuserannotatedmedicationpredicatekeypathisarchived
url: https://developer.apple.com/documentation/healthkit/hkuserannotatedmedicationpredicatekeypathisarchived
kind: var
module: HealthKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# HKUserAnnotatedMedicationPredicateKeyPathIsArchived

*Global Variable*

The key path you use to create predicates for the medication’s archived status.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
let HKUserAnnotatedMedicationPredicateKeyPathIsArchived: String
```

## Discussion

Use to predicate against the [`isArchived`](hkuserannotatedmedication/isarchived.md) property of a medication.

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
