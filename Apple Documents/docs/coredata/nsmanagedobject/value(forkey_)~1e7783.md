---
title: "value(forKey:)"
path: /documentation/coredata/nsmanagedobject/value(forkey:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/value(forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# value(forKey:)

*Instance Method*

Returns the value for the property specified by `key`.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func value(forKey key: String) -> Any?
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

The value of the property specified by `key`.

## Discussion

If `key` is not a property defined by the model, the method raises an exception. This method is overridden by `NSManagedObject` to access the managed object’s generic dictionary storage unless the receiver’s class explicitly provides key-value coding compliant accessor methods for `key`.

> **Important**
>
>  You must not override this method.

## See Also

### Related Documentation

- [`setObservationInfo(_:)`](setobservationinfo(__)~9cbe51.md) — Sets the observation info of the managed object.

### Supporting Key-Value Coding

- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the specified property of the managed object to the specified value.
- [`primitiveValue(forKey:)`](primitivevalue(forkey_)~a31fa6.md) — Returns the value for the specified property from the managed object’s private internal storage .
- [`setPrimitiveValue(_:forKey:)`](setprimitivevalue(__forkey_)~e16e8e.md) — Sets the value of a given property in the managed object’s private internal storage.
- [`objectIDs(forRelationshipNamed:)`](objectids(forrelationshipnamed_)~84aae2.md) — Returns the object IDs for all of the managed objects that are in the named relationship.
