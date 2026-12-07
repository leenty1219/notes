---
title: "adding(_:)"
path: /documentation/foundation/nsset/adding(_:)
url: https://developer.apple.com/documentation/foundation/nsset/adding(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# adding(_:)

*Instance Method*

Returns a new set formed by adding a given object to the receiving set.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func adding(_ anObject: Any) -> Set<AnyHashable>
```

## Parameters

- `anObject`: The object to add to the set.

## Return Value

A new set formed by adding `anObject` to the receiving set.

## See Also

### Creating a Set

- [`init(object:)`](init(object_)~3d51e2.md) — Creates and returns a set that contains a single given object.
- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`addingObjects(from:)`](addingobjects(from_)-2i31h~382435.md) — Returns a new set formed by adding the objects in a given set to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.
