---
title: "add(_:)"
path: /documentation/foundation/nsmutablearray/add(_:)
url: https://developer.apple.com/documentation/foundation/nsmutablearray/add(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# add(_:)

*Instance Method*

Inserts a given object at the end of the array.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func add(_ anObject: Any)
```

## Parameters

- `anObject`: The object to add to the end of the array’s content. This value must not be `nil`.

  > **Important**
>
>  Raises an `NSInvalidArgumentException` if `anObject` is `nil`.

## See Also

### Related Documentation

- [`remove(_:)`](remove(__)~429b14.md) — Removes all occurrences in the array of a given object.
- [`setArray(_:)`](setarray(__)~8fc8b5.md) — Sets the receiving array’s elements to those in another given array.

### Adding Objects

- [`addObjects(from:)`](addobjects(from_)~01b8a0.md) — Adds the objects contained in another given array to the end of the receiving array’s content.
- [`insert(_:at:)`](insert(__at_)-5dbx5~7174ca.md) — Inserts a given object into the array’s contents at a given index.
- [`insert(_:at:)`](insert(__at_)-73pln~f5f9c2.md) — Inserts the objects in the provided array into the receiving array at the specified indexes.
