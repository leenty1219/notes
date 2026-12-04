---
title: "objectEnumerator()"
path: /documentation/foundation/nshashtable/objectenumerator()
url: https://developer.apple.com/documentation/foundation/nshashtable/objectenumerator()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectEnumerator()

*Instance Method*

Returns an enumerator object that lets you access each object in the hash table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func objectEnumerator() -> NSEnumerator
```

## Return Value

An enumerator object that lets you access each object in the hash table.

## Discussion

The following code fragment illustrates how you can use this method.

```objc
NSEnumerator *enumerator = [myHashTable objectEnumerator];
id value;
 
while ((value = [enumerator nextObject])) {
    /* code that acts on the hash table's values */
}
```

### Special Considerations

It is more efficient to use the fast enumeration protocol (see [`NSFastEnumeration`](../nsfastenumeration.md)).

## See Also

### Accessing Content

- [`anyObject`](anyobject.md) — One of the objects in the hash table.
- [`allObjects`](allobjects.md) — The hash table’s members.
- [`setRepresentation`](setrepresentation.md) — A set that contains the hash table’s members.
- [`count`](count.md) — The number of elements in the hash table.
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether the hash table contains a given object.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether the hash table contains a given object, and returns that object if it is present
