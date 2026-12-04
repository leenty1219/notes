---
title: "makeObjectsPerformSelector:withObject:"
path: /documentation/foundation/nsarray/makeobjectsperformselector:withobject:
url: https://developer.apple.com/documentation/foundation/nsarray/makeobjectsperformselector:withobject:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# makeObjectsPerformSelector:withObject:

*Instance Method*

Sends the `aSelector` message to each object in the array, starting with the first object and continuing through the array to the last object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
- (void) makeObjectsPerformSelector:(SEL) aSelector withObject:(id) argument;
```

## Parameters

- `aSelector`: A selector that identifies the message to send to the objects in the array. The method must take a single argument of type id, and must not have the side effect of modifying the receiving array.
- `argument`: The object to send as the argument to each invocation of the `aSelector` method.

## Discussion

This method raises an `NSInvalidArgumentException` if `aSelector` is `NULL`.

## See Also

### Sending Messages to Elements

- [`makeObjectsPerformSelector:`](makeobjectsperformselector_~c36c42.md) — Sends to each object in the array the message identified by a given selector, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(_:)`](enumerateobjects(__)~b60924.md) — Executes a given closure or block using each object in the array, starting with the first object and continuing through the array to the last object.
- [`enumerateObjects(options:using:)`](enumerateobjects(options_using_)~fef243.md) — Executes a given closure or block using each object in the array with the specified options.
- [`enumerateObjects(at:options:using:)`](enumerateobjects(at_options_using_)~becdab.md) — Executes a given block using the objects in the array at the specified indexes.
