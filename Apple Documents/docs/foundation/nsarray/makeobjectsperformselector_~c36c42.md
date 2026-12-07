---
title: "makeObjectsPerformSelector:"
path: /documentation/foundation/nsarray/makeobjectsperformselector:
url: https://developer.apple.com/documentation/foundation/nsarray/makeobjectsperformselector:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeObjectsPerformSelector:

*Instance Method*

Sends to each object in the array the message identified by a given selector, starting with the first object and continuing through the array to the last object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) makeObjectsPerformSelector:(SEL) aSelector;
```

## Parameters

- `aSelector`: A selector that identifies the message to send to the objects in the array. The method must not take any arguments, and must not have the side effect of modifying the receiving array.

## Discussion

This method raises an `NSInvalidArgumentException` if `aSelector` is `NULL`.

## See Also

### Sending Messages to Elements

- [`makeObjectsPerformSelector:withObject:`](makeobjectsperformselector_withobject_~f22fec.md) — Sends the `aSelector` message to each object in the array, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given closure or block using each object in the array, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given closure or block using each object in the array with the specified options.
- [`enumerateObjects(at:options:using:)`](enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the array at the specified indexes.
