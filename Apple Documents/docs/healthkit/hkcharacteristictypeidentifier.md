---
title: "HKCharacteristicTypeIdentifier"
path: /documentation/healthkit/hkcharacteristictypeidentifier
url: https://developer.apple.com/documentation/healthkit/hkcharacteristictypeidentifier
kind: struct
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS"
---

# HKCharacteristicTypeIdentifier

*Structure*

The identifiers that create characteristic type objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS

```swift
struct HKCharacteristicTypeIdentifier
```

## Overview

To create an [`HKCharacteristicType`](hkcharacteristictype.md) instance, pass an [`HKCharacteristicTypeIdentifier`](hkcharacteristictypeidentifier.md) value to the [`characteristicType(forIdentifier:)`](hkobjecttype/characteristictype(foridentifier_)~6c5dc1.md) method.

## Topics

### Characteristic Types

- [`activityMoveMode`](hkcharacteristictypeidentifier/activitymovemode.md) — A characteristic identifier for the user’s activity mode.
- [`biologicalSex`](hkcharacteristictypeidentifier/biologicalsex.md) — A characteristic type identifier for the user’s sex.
- [`bloodType`](hkcharacteristictypeidentifier/bloodtype.md) — A characteristic type identifier for the user’s blood type.
- [`dateOfBirth`](hkcharacteristictypeidentifier/dateofbirth.md) — A characteristic type identifier for the user’s date of birth.
- [`fitzpatrickSkinType`](hkcharacteristictypeidentifier/fitzpatrickskintype.md) — A characteristic type identifier for the user’s skin type.
- [`wheelchairUse`](hkcharacteristictypeidentifier/wheelchairuse.md) — A characteristic identifier for the user’s use of a wheelchair.

### Initializers

- [`init(rawValue:)`](hkcharacteristictypeidentifier/init(rawvalue_)~856649.md) — Returns a newly initialized characteristic type identifier using the provided string.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating characteristic types

- [`characteristicType(forIdentifier:)`](hkobjecttype/characteristictype(foridentifier_)~6c5dc1.md) — Returns the shared characteristic type for the provided identifier.
