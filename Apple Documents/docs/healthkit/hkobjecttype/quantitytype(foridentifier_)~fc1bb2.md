---
title: "quantityType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/quantitytype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/quantitytype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# quantityType(forIdentifier:)

*Type Method*

Returns the shared quantity type for the provided identifier.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func quantityType(forIdentifier identifier: HKQuantityTypeIdentifier) -> HKQuantityType?
```

## Parameters

- `identifier`: A quantity type identifier. For a list of valid identifiers, see [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md).

## Return Value

The shared `HKQuantityType` instance based on the provided identifier.

## Mentioned in

- [Saving data to HealthKit](../saving-data-to-healthkit.md)

## Discussion

This method returns an instance of the [`HKQuantityType`](../hkquantitytype.md) concrete subclass. HealthKit uses quantity types to create samples that store a numerical value. Use quantity type instances to create quantity samples that you can save in the HealthKit store. For more information, see [`HKQuantitySample`](../hkquantitysample.md).

## See Also

### Creating quantity types

- [`HKQuantityTypeIdentifier`](../hkquantitytypeidentifier.md) — The identifiers that create quantity type objects.
