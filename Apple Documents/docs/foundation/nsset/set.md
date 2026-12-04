---
title: "set"
path: /documentation/foundation/nsset/set
url: https://developer.apple.com/documentation/foundation/nsset/set
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# set

*Type Method*

Creates and returns an empty set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) set;
```

## Return Value

A new empty set.

## Discussion

This method is declared primarily for the use of mutable subclasses of `NSSet`.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Creating a Set

- [`setWithArray:`](setwitharray_~47e9e5.md) — Creates and returns a set containing a uniqued collection of the objects contained in a given array.
- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns a set that contains a single given object.
- [`setWithObjects:`](setwithobjects_~55c468.md) — Creates and returns a set containing the objects in a given argument list.
- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`setWithSet:`](setwithset_~cbc5a8.md) — Creates and returns a set containing the objects from another set.
- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new set formed by adding a given object to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-2i31h~382435.md) — Returns a new set formed by adding the objects in a given set to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.
