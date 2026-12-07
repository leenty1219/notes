---
title: "addingObjects(from:)"
path: /documentation/foundation/nsset/addingobjects(from:)-2i31h
url: https://developer.apple.com/documentation/foundation/nsset/addingobjects(from:)-2i31h
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# addingObjects(from:)

*Instance Method*

Returns a new set formed by adding the objects in a given set to the receiving set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func addingObjects(from other: Set<AnyHashable>) -> Set<AnyHashable>
```

## Parameters

- `other`: The set of objects to add to the receiving set.

## Return Value

A new set formed by adding the objects in `other` to the receiving set.

## See Also

### Creating a Set

- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns a set that contains a single given object.
- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new set formed by adding a given object to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.
