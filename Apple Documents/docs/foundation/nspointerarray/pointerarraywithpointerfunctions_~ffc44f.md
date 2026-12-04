---
title: "pointerArrayWithPointerFunctions:"
path: /documentation/foundation/nspointerarray/pointerarraywithpointerfunctions:
url: https://developer.apple.com/documentation/foundation/nspointerarray/pointerarraywithpointerfunctions:
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pointerArrayWithPointerFunctions:

*Type Method*

A new pointer array initialized to use the given functions.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (NSPointerArray *) pointerArrayWithPointerFunctions:(NSPointerFunctions *) functions;
```

## Parameters

- `functions`: The pointer functions for the new instance.

## Return Value

A new pointer array initialized to use the given pointer functions.

## See Also

### Creating and Initializing a New Pointer Array

- [`init(options:)`](init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`init(pointerFunctions:)`](init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`pointerArrayWithOptions:`](pointerarraywithoptions_~da1ebd.md) — Returns a new pointer array initialized to use the given options.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`pointerArrayWithStrongObjects`](pointerarraywithstrongobjects.md) — Returns a new pointer array that maintains strong references to its elements. *(deprecated)*
- [`weakObjects()`](weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.
- [`pointerArrayWithWeakObjects`](pointerarraywithweakobjects.md) — Returns a new pointer array that maintains weak references to its elements. *(deprecated)*
