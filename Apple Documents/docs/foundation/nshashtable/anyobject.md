---
title: "anyObject"
path: /documentation/foundation/nshashtable/anyobject
url: https://developer.apple.com/documentation/foundation/nshashtable/anyobject
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# anyObject

*Instance Property*

One of the objects in the hash table.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var anyObject: ObjectType? { get }
```

## Discussion

One of the objects in the hash table, or `nil` if the hash table contains no objects.

The object returned is chosen at the hash table’s convenience—the selection is not guaranteed to be random.

## See Also

### Accessing Content

- [`allObjects`](allobjects.md) — The hash table’s members.
- [`setRepresentation`](setrepresentation.md) — A set that contains the hash table’s members.
- [`count`](count.md) — The number of elements in the hash table.
- [`contains(_:)`](contains(__)~6f3567.md) — Returns a Boolean value that indicates whether the hash table contains a given object.
- [`member(_:)`](member(__)~8c1c2e.md) — Determines whether the hash table contains a given object, and returns that object if it is present
- [`objectEnumerator()`](objectenumerator().md) — Returns an enumerator object that lets you access each object in the hash table.
