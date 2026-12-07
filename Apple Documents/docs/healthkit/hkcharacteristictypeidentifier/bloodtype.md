---
title: "bloodType"
path: /documentation/healthkit/hkcharacteristictypeidentifier/bloodtype
url: https://developer.apple.com/documentation/healthkit/hkcharacteristictypeidentifier/bloodtype
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# bloodType

*Type Property*

A characteristic type identifier for the user’s blood type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let bloodType: HKCharacteristicTypeIdentifier
```

## Discussion

This type uses values from the [`HKBloodType`](../hkbloodtype.md) enum.

## See Also

### Related Documentation

- [`HKCharacteristicType`](../hkcharacteristictype.md) — A type that represents data that doesn’t typically change over time.
- [`HKCharacteristicTypeIdentifier`](../hkcharacteristictypeidentifier.md) — The identifiers that create characteristic type objects.
- [`HKBloodType`](../hkbloodtype.md) — Constants indicating the user’s blood type.
- [`HKBloodTypeObject`](../hkbloodtypeobject.md) — This class acts as a wrapper for the [`HKBloodType`](../hkbloodtype.md) enumeration.

### Characteristic identifiers

- [`activityMoveMode`](activitymovemode.md) — A characteristic identifier for the user’s activity mode.
- [`biologicalSex`](biologicalsex.md) — A characteristic type identifier for the user’s sex.
- [`dateOfBirth`](dateofbirth.md) — A characteristic type identifier for the user’s date of birth.
- [`fitzpatrickSkinType`](fitzpatrickskintype.md) — A characteristic type identifier for the user’s skin type.
- [`wheelchairUse`](wheelchairuse.md) — A characteristic identifier for the user’s use of a wheelchair.
