---
title: "characteristicType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/characteristictype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/characteristictype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# characteristicType(forIdentifier:)

*Type Method*

Returns the shared characteristic type for the provided identifier.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func characteristicType(forIdentifier identifier: HKCharacteristicTypeIdentifier) -> HKCharacteristicType?
```

## Parameters

- `identifier`: A characteristic type identifier. For a list of valid identifiers, see [`HKCharacteristicTypeIdentifier`](../hkcharacteristictypeidentifier.md).

## Return Value

The shared `HKCharacteristicType` instance based on the provided identifier.

## Discussion

This method returns an instance of the [`HKCharacteristicType`](../hkcharacteristictype.md) concrete subclass. Characteristic types represent data that doesn’t typically change over time. Unlike the other object types, characteristic types cannot be used to create new HealthKit objects. Instead, users must enter and edit their characteristic data using the Health app. Characteristic types are used only when asking for permission to read data from the HealthKit store.

## See Also

### Creating characteristic types

- [`HKCharacteristicTypeIdentifier`](../hkcharacteristictypeidentifier.md) — The identifiers that create characteristic type objects.
