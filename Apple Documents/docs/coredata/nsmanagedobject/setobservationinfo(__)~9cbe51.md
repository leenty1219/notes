---
title: "setObservationInfo(_:)"
path: /documentation/coredata/nsmanagedobject/setobservationinfo(_:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/setobservationinfo(_:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+"
---

# setObservationInfo(_:)

*Instance Method*

Sets the observation info of the managed object.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+

```swift
func setObservationInfo(_ inObservationInfo: UnsafeMutableRawPointer?)
```

## Parameters

- `inObservationInfo`: The new observation info for the receiver.

## Discussion

For more about observation information, see [Key-Value Observing Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueObserving/KeyValueObserving.html#//apple_ref/doc/uid/10000177i).

## See Also

### Supporting Key-Value Observing

- [`didAccessValue(forKey:)`](didaccessvalue(forkey_)~f941a7.md) — Provides support for key-value observing access notification.
- [`observationInfo()`](observationinfo().md) — Returns the observation info of the managed object.
- [`willAccessValue(forKey:)`](willaccessvalue(forkey_)~7dd949.md) — Provides support for key-value observing access notification.
- [`didChangeValue(forKey:)`](didchangevalue(forkey_)~c8fa6e.md) — Provides an opportunity to respond when a value of a given property has changed.
- [`didChangeValue(forKey:withSetMutation:using:)`](didchangevalue(forkey_withsetmutation_using_)~4079e4.md) — Provides an opportunity to respond when a change was made to a specified to-many relationship.
- [`willChangeValue(forKey:)`](willchangevalue(forkey_)~3170fc.md) — Provides an opportunity to respond when a value of a given property is about to change.
- [`willChangeValue(forKey:withSetMutation:using:)`](willchangevalue(forkey_withsetmutation_using_)~b32cf8.md) — Provides an opportunity to respond when a change is about to be made to a specified to-many relationship.
