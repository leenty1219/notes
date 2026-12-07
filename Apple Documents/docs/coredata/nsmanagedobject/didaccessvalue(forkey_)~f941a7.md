---
title: "didAccessValue(forKey:)"
path: /documentation/coredata/nsmanagedobject/didaccessvalue(forkey:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/didaccessvalue(forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# didAccessValue(forKey:)

*Instance Method*

Provides support for key-value observing access notification.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func didAccessValue(forKey key: String?)
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Discussion

Together with [`willAccessValue(forKey:)`](willaccessvalue(forkey_)~7dd949.md), this method is used to fire faults, to maintain inverse relationships, and so on. Each read access must be wrapped in this method pair (in the same way that each write access must be wrapped in the `willChangeValueForKey:`/`didChangeValueForKey:` method pair). In the default implementation of `NSManagedObject` these methods are invoked for you automatically. If, say, you create a custom subclass that uses explicit instance variables, you must invoke them yourself, as in the following example.

```objc
- (NSString *)firstName
{
    [self willAccessValueForKey:@"firstName"];
    NSString *rtn = firstName;
    [self didAccessValueForKey:@"firstName"];
    return rtn;
}
```

## See Also

### Supporting Key-Value Observing

- [`observationInfo()`](observationinfo().md) — Returns the observation info of the managed object.
- [`setObservationInfo(_:)`](setobservationinfo(__)~9cbe51.md) — Sets the observation info of the managed object.
- [`willAccessValue(forKey:)`](willaccessvalue(forkey_)~7dd949.md) — Provides support for key-value observing access notification.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Provides an opportunity to respond when a value of a given property has changed.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Provides an opportunity to respond when a change was made to a specified to-many relationship.
- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Provides an opportunity to respond when a value of a given property is about to change.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Provides an opportunity to respond when a change is about to be made to a specified to-many relationship.
