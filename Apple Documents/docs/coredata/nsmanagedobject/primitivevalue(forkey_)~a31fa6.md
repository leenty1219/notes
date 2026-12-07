---
title: "primitiveValue(forKey:)"
path: /documentation/coredata/nsmanagedobject/primitivevalue(forkey:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/primitivevalue(forkey:)
kind: method
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# primitiveValue(forKey:)

*Instance Method*

Returns the value for the specified property from the managed object’s private internal storage .

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func primitiveValue(forKey key: String) -> Any?
```

## Parameters

- `key`: The name of one of the receiver’s properties.

## Return Value

The value of the property specified by `key`. Returns `nil` if no value has been set.

## Discussion

This method does not invoke the access notification methods ([`willAccessValue(forKey:)`](willaccessvalue(forkey_)~7dd949.md) and [`didAccessValue(forKey:)`](didaccessvalue(forkey_)~f941a7.md)). This method is used primarily by subclasses that implement custom accessor methods that need direct access to the receiver’s private storage.

### Special Considerations

Subclasses should not override this method.

The following points also apply:

- Primitive accessor methods are only supported on *modeled* properties. If you invoke a primitive accessor on an unmodeled property, it will instead operate upon a random modeled property. (The debug libraries and frameworks (available from [Apple Developer Website](http://developer.apple.com/)) have assertions to test for passing unmodeled keys to these methods.)
- You are strongly encouraged to use the dynamically-generated accessors rather than using this method directly (for example, `primitiveName:` instead of `primitiveValueForKey:@"name"`). The dynamic accessors are much more efficient, and allow for compile-time checking.

## See Also

### Related Documentation

- [`setObservationInfo(_:)`](setobservationinfo(__)~9cbe51.md) — Sets the observation info of the managed object.

### Supporting Key-Value Coding

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for the property specified by `key`.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the specified property of the managed object to the specified value.
- [`setPrimitiveValue(_:forKey:)`](setprimitivevalue(__forkey_)~e16e8e.md) — Sets the value of a given property in the managed object’s private internal storage.
- [`objectIDs(forRelationshipNamed:)`](objectids(forrelationshipnamed_)~84aae2.md) — Returns the object IDs for all of the managed objects that are in the named relationship.
