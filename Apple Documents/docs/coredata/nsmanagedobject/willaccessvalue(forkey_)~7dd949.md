---
title: "willAccessValue(forKey:)"
path: /documentation/coredata/nsmanagedobject/willaccessvalue(forkey:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/willaccessvalue(forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# willAccessValue(forKey:)

*Instance Method*

Provides support for key-value observing access notification.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func willAccessValue(forKey key: String?)
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Discussion

See [`didAccessValue(forKey:)`](didaccessvalue(forkey_)~f941a7.md) for more details. You can invoke this method with the `key` value of `nil` to ensure that a fault has been fired, as illustrated by the following example.

```objc
[aManagedObject willAccessValueForKey:nil];
```

## See Also

### Supporting Key-Value Observing

- [`didAccessValue(forKey:)`](didaccessvalue(forkey_)~f941a7.md) — Provides support for key-value observing access notification.
- [`observationInfo()`](observationinfo().md) — Returns the observation info of the managed object.
- [`setObservationInfo(_:)`](setobservationinfo(__)~9cbe51.md) — Sets the observation info of the managed object.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Provides an opportunity to respond when a value of a given property has changed.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Provides an opportunity to respond when a change was made to a specified to-many relationship.
- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Provides an opportunity to respond when a value of a given property is about to change.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Provides an opportunity to respond when a change is about to be made to a specified to-many relationship.
