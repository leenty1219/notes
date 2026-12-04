---
title: "objectIDs(forRelationshipNamed:)"
path: /documentation/coredata/nsmanagedobject/objectids(forrelationshipnamed:)
url: https://developer.apple.com/documentation/coredata/nsmanagedobject/objectids(forrelationshipnamed:)
kind: method
module: Core Data
platforms: "iOS 8.3+, iPadOS 8.3+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# objectIDs(forRelationshipNamed:)

*Instance Method*

Returns the object IDs for all of the managed objects that are in the named relationship.

**Availability:** iOS 8.3+, iPadOS 8.3+, Mac Catalyst 13.1+, macOS 10.11+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func objectIDs(forRelationshipNamed key: String) -> [NSManagedObjectID]
```

## See Also

### Supporting Key-Value Coding

- [`value(forKey:)`](value(forkey_)~1e7783.md) — Returns the value for the property specified by `key`.
- [`setValue(_:forKey:)`](setvalue(__forkey_)~d0d7c8.md) — Sets the specified property of the managed object to the specified value.
- [`primitiveValue(forKey:)`](primitivevalue(forkey_)~a31fa6.md) — Returns the value for the specified property from the managed object’s private internal storage .
- [`setPrimitiveValue(_:forKey:)`](setprimitivevalue(__forkey_)~e16e8e.md) — Sets the value of a given property in the managed object’s private internal storage.
