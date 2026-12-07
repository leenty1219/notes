---
title: "NSValidationObjectErrorKey"
path: /documentation/coredata/nsvalidationobjecterrorkey
url: https://developer.apple.com/documentation/coredata/nsvalidationobjecterrorkey
kind: var
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# NSValidationObjectErrorKey

*Global Variable*

The error key for the object that failed to validate.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
let NSValidationObjectErrorKey: String
```

## See Also

### Managing Data Validation

- [`validateValue(_:forKey:)`](nsmanagedobject/validatevalue(__forkey_)~6b00e3.md) — Validates a property value for a given key.
- [`validateForDelete()`](nsmanagedobject/validatefordelete().md) — Determines whether the managed object can be deleted in its current state.
- [`validateForInsert()`](nsmanagedobject/validateforinsert().md) — Determines whether the managed object can be inserted in its current state.
- [`validateForUpdate()`](nsmanagedobject/validateforupdate().md) — Determines whether the managed object’s current state is valid.
- [Validation error codes](1535452-validation-error-codes.md) — Error codes relating to the validation of managed objects.
- [`NSValidationKeyErrorKey`](nsvalidationkeyerrorkey.md) — The error key for the attribute that failed to validate.
- [`NSValidationPredicateErrorKey`](nsvalidationpredicateerrorkey.md) — The error key for the predicate that failed to validate.
- [`NSValidationValueErrorKey`](nsvalidationvalueerrorkey.md) — The error key for the value that failed to validate.
