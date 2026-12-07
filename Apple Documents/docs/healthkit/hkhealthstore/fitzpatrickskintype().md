---
title: "fitzpatrickSkinType()"
path: /documentation/healthkit/hkhealthstore/fitzpatrickskintype()
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/fitzpatrickskintype()
kind: method
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# fitzpatrickSkinType()

*Instance Method*

Reads the user’s Fitzpatrick Skin Type from the HealthKit store.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func fitzpatrickSkinType() throws -> HKFitzpatrickSkinTypeObject
```

## Return Value

A skin type object representing the skin type selected by the user.

## Mentioned in

- [About the HealthKit framework](../about-the-healthkit-framework.md)

## Discussion

If the user has not yet specified a skin type, or if the user has denied your app permission to read the skin type, this method returns [`HKFitzpatrickSkinType.notSet`](../hkfitzpatrickskintype/notset.md).

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## Topics

### Possible Values

- [`HKFitzpatrickSkinTypeObject`](../hkfitzpatrickskintypeobject.md) — This class acts as a wrapper for the [`HKFitzpatrickSkinType`](../hkfitzpatrickskintype.md) enumeration.
- [`HKFitzpatrickSkinType`](../hkfitzpatrickskintype.md) — Categories representing the user’s skin type based on the Fitzpatrick scale.

## See Also

### Reading characteristic data

- [`biologicalSex()`](biologicalsex().md) — Reads someone’s biological sex from the HealthKit store.
- [`bloodType()`](bloodtype().md) — Reads the user’s blood type from the HealthKit store.
- [`dateOfBirth()`](dateofbirth().md) — Reads the user’s date of birth from the HealthKit store as a date value. *(deprecated)*
- [`dateOfBirthComponents()`](dateofbirthcomponents().md) — Reads the user’s date of birth from the HealthKit store as date components.
- [`wheelchairUse()`](wheelchairuse().md) — Reads the user’s wheelchair use from the HealthKit store.
