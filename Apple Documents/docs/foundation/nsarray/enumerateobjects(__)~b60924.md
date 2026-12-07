---
title: "enumerateObjects(_:)"
path: /documentation/foundation/nsarray/enumerateobjects(_:)
url: https://developer.apple.com/documentation/foundation/nsarray/enumerateobjects(_:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateObjects(_:)

*Instance Method*

Executes a given closure or block using each object in the array, starting with the first object and continuing through the array to the last object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateObjects(_ block: (Any, Int, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `block`: A closure or block to execute for each object in the array, taking three arguments:

  - The object.
- The index of the object in the array.
- A reference to a Boolean value, which the closure can set to [`true`](../../swift/true.md) in order to stop further enumeration of the array. If a closure stops further enumeration, that closure continues to run until it’s finished.

## Discussion

This method executes synchronously. Values allocated within the block are deallocated after the block is executed.

## See Also

### Sending Messages to Elements

- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given closure or block using each object in the array with the specified options.
- [`enumerateObjects(at:options:using:)`](enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the array at the specified indexes.
