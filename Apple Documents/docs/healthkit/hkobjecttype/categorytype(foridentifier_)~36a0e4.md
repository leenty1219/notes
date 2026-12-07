---
title: "categoryType(forIdentifier:)"
path: /documentation/healthkit/hkobjecttype/categorytype(foridentifier:)
url: https://developer.apple.com/documentation/healthkit/hkobjecttype/categorytype(foridentifier:)
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# categoryType(forIdentifier:)

*Type Method*

Returns the shared category type for the provided identifier.

**Availability:** iOS 8.0+ (deprecated 27.2), iPadOS 8.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 13.0+, visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func categoryType(forIdentifier identifier: HKCategoryTypeIdentifier) -> HKCategoryType?
```

## Parameters

- `identifier`: A category type identifier. For a list of valid identifiers, see [`HKCategoryTypeIdentifier`](../hkcategorytypeidentifier.md).

## Return Value

The shared `HKCategoryType` instance based on the provided identifier.

## Discussion

This method returns an instance of the [`HKCategoryType`](../hkcategorytype.md) concrete subclass. HealthKit uses category types to represent data that can be categorized into an enumeration of values. Use category type instances to create category samples that you can then save in the HealthKit store. For more information, see [`HKCategorySample`](../hkcategorysample.md).

## See Also

### Creating category types

- [`HKCategoryTypeIdentifier`](../hkcategorytypeidentifier.md) — Identifiers for creating category types.
