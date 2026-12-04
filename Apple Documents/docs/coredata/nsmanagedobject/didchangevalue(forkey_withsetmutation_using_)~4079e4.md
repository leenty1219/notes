---
title: "didChangeValue(forKey:withSetMutation:using:)"
path: /documentation/coredata/nsmanagedobject/didchangevalue(forkey:withsetmutation:using:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/didchangevalue(forkey:withsetmutation:using:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# didChangeValue(forKey:withSetMutation:using:)

*Instance Method*

Provides an opportunity to respond when a change was made to a specified to-many relationship.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func didChangeValue(forKey inKey: String, withSetMutation inMutationKind: NSKeyValueSetMutationKind, using inObjects: Set<AnyHashable>)
```

## Parameters

- `inKey`: The name of a property that is a to-many relationship.
- `inMutationKind`: The type of change that was made.
- `inObjects`: The objects that were involved in the change (see [`NSKeyValueSetMutationKind`](../../foundation/nskeyvaluesetmutationkind.md)).

## Discussion

For more details, see [Key-Value Observing Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueObserving/KeyValueObserving.html#//apple_ref/doc/uid/10000177i).

You must not override this method.

## See Also

### Supporting Key-Value Observing

- [`didAccessValue(forKey:)`](didaccessvalue(forkey_)~f941a7.md) — Provides support for key-value observing access notification.
- [`observationInfo()`](observationinfo().md) — Returns the observation info of the managed object.
- [`setObservationInfo(_:)`](setobservationinfo(__)~9cbe51.md) — Sets the observation info of the managed object.
- [`willAccessValue(forKey:)`](willaccessvalue(forkey_)~7dd949.md) — Provides support for key-value observing access notification.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Provides an opportunity to respond when a value of a given property has changed.
- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Provides an opportunity to respond when a value of a given property is about to change.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Provides an opportunity to respond when a change is about to be made to a specified to-many relationship.
