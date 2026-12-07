---
title: "validateForDelete()"
path: /documentation/coredata/nsmanagedobject/validatefordelete()
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/validatefordelete()
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# validateForDelete()

*Instance Method*

Determines whether the managed object can be deleted in its current state.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func validateForDelete() throws
```

## Discussion

An object cannot be deleted if it has a relationship has a “deny” delete rule and that relationship has a destination object.

`NSManagedObject`‘s implementation sends the receiver’s entity description a message which performs basic checking based on the presence or absence of values.

> **Important**
>
>  Subclasses should invoke super’s implementation before performing their own validation, and should combine any error returned by super’s implementation with their own (see Managed Object Validation).

## See Also

### Managing Data Validation

- [`validateValue(_:forKey:)`](validatevalue(__forkey_)~6b00e3.md) — Validates a property value for a given key.
- [`validateForInsert()`](validateforinsert().md) — Determines whether the managed object can be inserted in its current state.
- [`validateForUpdate()`](validateforupdate().md) — Determines whether the managed object’s current state is valid.
- [Validation error codes](../1535452-validation-error-codes.md) — Error codes relating to the validation of managed objects.
- [`NSValidationKeyErrorKey`](../nsvalidationkeyerrorkey.md) — The error key for the attribute that failed to validate.
- [`NSValidationObjectErrorKey`](../nsvalidationobjecterrorkey.md) — The error key for the object that failed to validate.
- [`NSValidationPredicateErrorKey`](../nsvalidationpredicateerrorkey.md) — The error key for the predicate that failed to validate.
- [`NSValidationValueErrorKey`](../nsvalidationvalueerrorkey.md) — The error key for the value that failed to validate.
