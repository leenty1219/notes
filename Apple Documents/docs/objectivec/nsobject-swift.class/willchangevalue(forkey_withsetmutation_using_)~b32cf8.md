---
title: "willChangeValue(forKey:withSetMutation:using:)"
path: /documentation/objectivec/nsobject-swift.class/willchangevalue(forkey:withsetmutation:using:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/willchangevalue(forkey:withsetmutation:using:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# willChangeValue(forKey:withSetMutation:using:)

*Instance Method*

Informs the observed object that the specified change is about to be made to a specified unordered to-many relationship.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func willChangeValue(forKey key: String, withSetMutation mutationKind: NSKeyValueSetMutationKind, using objects: Set<AnyHashable>)
```

## Parameters

- `key`: The name of a property that is an unordered to-many relationship
- `mutationKind`: The type of change that will be made.
- `objects`: The objects that are involved in the change (see [`NSKeyValueSetMutationKind`](../../foundation/nskeyvaluesetmutationkind.md)).

## Discussion

Use this method when implementing key-value observer compliance manually.

> **Important**
>
>  After the values have been changed, a corresponding [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) must be invoked with the same parameters.

### Special Considerations

You rarely need to override this method in subclasses, but if you do, be sure to call `super`.

## See Also

### Notifying Observers of Changes

- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Informs the observed object that the value of a given property is about to change.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Informs the observed object that the value of a given property has changed.
- [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md) — Informs the observed object that the specified change is about to be executed at given indexes for a specified ordered to-many relationship.
- [`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) — Informs the observed object that the specified change has occurred on the indexes for a specified ordered to-many relationship.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Informs the observed object that the specified change was made to a specified unordered to-many relationship.
