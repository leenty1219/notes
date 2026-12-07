---
title: "init(object:)"
path: /documentation/foundation/nsset/init(object:)
url: https://developer.apple.com/documentation/foundation/nsset/init(object:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(object:)

*Initializer*

Creates and returns a set that contains a single given object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(object: Any)
```

## Parameters

- `object`: The object to add to the new set. `object` receives a [`retain`](../../objectivec/nsobject-c.protocol/retain.md) message after being added to the set.

## Return Value

A new set that contains a single member, `object`.

## See Also

### Creating a Set

- [`init(objects:count:)`](init(objects_count_)-65ni4~bd0bbc.md) — Creates and returns a set containing a specified number of objects from a given C array of objects.
- [`adding(_:)`](adding(__)~2866f2.md) — Returns a new set formed by adding a given object to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-2i31h~382435.md) — Returns a new set formed by adding the objects in a given set to the receiving set.
- [`addingObjects(from:)`](addingobjects(from_)-544m9~e12720.md) — Returns a new set formed by adding the objects in a given array to the receiving set.
