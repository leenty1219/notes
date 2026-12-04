---
title: "pointerArrayWithOptions:"
path: /documentation/foundation/nspointerarray/pointerarraywithoptions:
url: https://developer.apple.com/documentation/foundation/nspointerarray/pointerarraywithoptions:
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pointerArrayWithOptions:

*Type Method*

Returns a new pointer array initialized to use the given options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSPointerArray *) pointerArrayWithOptions:(NSPointerFunctionsOptions) options;
```

## Parameters

- `options`: The pointer functions options for the new instance.

## Return Value

A new pointer array initialized to use the given options.

## See Also

### Creating and Initializing a New Pointer Array

- [`init(options:)`](init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`init(pointerFunctions:)`](init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`pointerArrayWithPointerFunctions:`](pointerarraywithpointerfunctions_~ffc44f.md) — A new pointer array initialized to use the given functions.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`pointerArrayWithStrongObjects`](pointerarraywithstrongobjects.md) — Returns a new pointer array that maintains strong references to its elements. *(deprecated)*
- [`weakObjects()`](weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.
- [`pointerArrayWithWeakObjects`](pointerarraywithweakobjects.md) — Returns a new pointer array that maintains weak references to its elements. *(deprecated)*
