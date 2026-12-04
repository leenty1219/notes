---
title: "NSValidationPredicateErrorKey"
path: /documentation/coredata/nsvalidationpredicateerrorkey
url: https://developer.apple.com/documentation/coredata/nsvalidationpredicateerrorkey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSValidationPredicateErrorKey

*Global Variable*

The error key for the predicate that failed to validate.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSValidationPredicateErrorKey: String
```

## See Also

### Managing Data Validation

- [`validateValue(_:forKey:)`](nsmanagedobject/validatevalue(__forkey_)~6b00e3.md) — Validates a property value for a given key.
- [`validateForDelete()`](nsmanagedobject/validatefordelete().md) — Determines whether the managed object can be deleted in its current state.
- [`validateForInsert()`](nsmanagedobject/validateforinsert().md) — Determines whether the managed object can be inserted in its current state.
- [`validateForUpdate()`](nsmanagedobject/validateforupdate().md) — Determines whether the managed object’s current state is valid.
- [Validation error codes](1535452-validation-error-codes.md) — Error codes relating to the validation of managed objects.
- [`NSValidationKeyErrorKey`](nsvalidationkeyerrorkey.md) — The error key for the attribute that failed to validate.
- [`NSValidationObjectErrorKey`](nsvalidationobjecterrorkey.md) — The error key for the object that failed to validate.
- [`NSValidationValueErrorKey`](nsvalidationvalueerrorkey.md) — The error key for the value that failed to validate.
