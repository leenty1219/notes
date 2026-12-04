---
title: "didChangeValue(forKey:withSetMutation:using:)"
path: /documentation/objectivec/nsobject-swift.class/didchangevalue(forkey:withsetmutation:using:)
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/didchangevalue(forkey:withsetmutation:using:)
kind: method
module: Objective-C Runtime
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# didChangeValue(forKey:withSetMutation:using:)

*Instance Method*

Informs the observed object that the specified change was made to a specified unordered to-many relationship.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func didChangeValue(forKey key: String, withSetMutation mutationKind: NSKeyValueSetMutationKind, using objects: Set<AnyHashable>)
```

## Parameters

- `key`: The name of a property that is an unordered to-many relationship
- `mutationKind`: The type of change that was made.
- `objects`: The objects that were involved in the change (see [`NSKeyValueSetMutationKind`](../../foundation/nskeyvaluesetmutationkind.md)).

## Discussion

Use this method when implementing key-value observer compliance manually. Calls to this method are always paired with a matching call to [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md).

### Special Considerations

You rarely need to override this method in subclasses, but if you do, be sure to call `super`.

## See Also

### Notifying Observers of Changes

- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Informs the observed object that the value of a given property is about to change.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Informs the observed object that the value of a given property has changed.
- [`willChange(_:valuesAt:forKey:)`](willchange(__valuesat_forkey_)~a9aa2b.md) — Informs the observed object that the specified change is about to be executed at given indexes for a specified ordered to-many relationship.
- [`didChange(_:valuesAt:forKey:)`](didchange(__valuesat_forkey_)~5bde18.md) — Informs the observed object that the specified change has occurred on the indexes for a specified ordered to-many relationship.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Informs the observed object that the specified change is about to be made to a specified unordered to-many relationship.
