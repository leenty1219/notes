---
title: "pointerArrayWithStrongObjects"
path: /documentation/foundation/nspointerarray/pointerarraywithstrongobjects
url: https://developer.apple.com/documentation/foundation/nspointerarray/pointerarraywithstrongobjects
kind: method
module: Foundation
platforms: "macOS 10.5+ (deprecated 10.8)"
---

# pointerArrayWithStrongObjects

*Type Method*

Returns a new pointer array that maintains strong references to its elements.

**Availability:** macOS 10.5+ (deprecated 10.8)

```occ
+ (id) pointerArrayWithStrongObjects;
```

## Return Value

A new pointer array that maintains strong references to its elements.

## See Also

### Creating and Initializing a New Pointer Array

- [`init(options:)`](init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`init(pointerFunctions:)`](init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`pointerArrayWithOptions:`](pointerarraywithoptions_~da1ebd.md) — Returns a new pointer array initialized to use the given options.
- [`pointerArrayWithPointerFunctions:`](pointerarraywithpointerfunctions_~ffc44f.md) — A new pointer array initialized to use the given functions.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`weakObjects()`](weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.
- [`pointerArrayWithWeakObjects`](pointerarraywithweakobjects.md) — Returns a new pointer array that maintains weak references to its elements. *(deprecated)*
