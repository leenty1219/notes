---
title: "dateOfBirth()"
path: /documentation/healthkit/hkhealthstore/dateofbirth()
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/dateofbirth()
kind: method
module: HealthKit
platforms: "iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# dateOfBirth()

*Instance Method*

Reads the user’s date of birth from the HealthKit store as a date value.

**Availability:** iOS 8.0+ (deprecated 10.0), iPadOS 8.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 13.0+, visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
func dateOfBirth() throws -> Date
```

## Return Value

An [`NSDate`](../../foundation/nsdate.md) object representing the user’s birthdate, or `nil`.

## Mentioned in

- [About the HealthKit framework](../about-the-healthkit-framework.md)

## Discussion

If the user has not yet specified a birth date, or if the user has denied your app permission to read the birth date, this method returns `nil`.

> **Handling Errors in Swift**
>
>  In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure.
>
> You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and `About Imported Cocoa Error Parameters`.

## See Also

### Reading characteristic data

- [`biologicalSex()`](biologicalsex().md) — Reads someone’s biological sex from the HealthKit store.
- [`bloodType()`](bloodtype().md) — Reads the user’s blood type from the HealthKit store.
- [`dateOfBirthComponents()`](dateofbirthcomponents().md) — Reads the user’s date of birth from the HealthKit store as date components.
- [`fitzpatrickSkinType()`](fitzpatrickskintype().md) — Reads the user’s Fitzpatrick Skin Type from the HealthKit store.
- [`wheelchairUse()`](wheelchairuse().md) — Reads the user’s wheelchair use from the HealthKit store.
