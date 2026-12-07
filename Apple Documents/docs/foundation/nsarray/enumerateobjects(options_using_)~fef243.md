---
title: "enumerateObjects(options:using:)"
path: /documentation/foundation/nsarray/enumerateobjects(options:using:)
url: https://developer.apple.com/documentation/foundation/nsarray/enumerateobjects(options:using:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateObjects(options:using:)

*Instance Method*

Executes a given closure or block using each object in the array with the specified options.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateObjects(options opts: NSEnumerationOptions = [], using block: (Any, Int, UnsafeMutablePointer<ObjCBool>) -> Void)
```

## Parameters

- `opts`: The options for the enumeration. For possible values, see [`NSEnumerationOptions`](../nsenumerationoptions.md).
- `block`: A closure or block to execute for each object in the array, taking three arguments:

  - The object.
- The index of the object in the array.
- A reference to a Boolean value, which the closure can set to [`true`](../../swift/true.md) in order to stop further enumeration of the array. If a closure stops further enumeration, that closure continues to run until it’s finished. When the [`concurrent`](../nsenumerationoptions/concurrent.md) enumeration option is specified, enumeration stops after all of the currently running closures finish.

## Discussion

This method executes synchronously. By default, the enumeration starts with the first object and continues serially through the array to the last object. You can specify [`concurrent`](../nsenumerationoptions/concurrent.md) and/or [`reverse`](../nsenumerationoptions/reverse.md) as enumeration options to modify this behavior.

## See Also

### Sending Messages to Elements

- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given closure or block using each object in the array, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(at:options:using:)`](enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the array at the specified indexes.
