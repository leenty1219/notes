---
title: "init(pointerFunctions:)"
path: /documentation/foundation/nspointerarray/init(pointerfunctions:)
url: https://developer.apple.com/documentation/foundation/nspointerarray/init(pointerfunctions:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(pointerFunctions:)

*Initializer*

Initializes the receiver to use the given functions.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(pointerFunctions functions: NSPointerFunctions)
```

## Parameters

- `functions`: The pointer functions for the new instance.

## Return Value

The receiver, initialized to use the given functions.

## See Also

### Creating and Initializing a New Pointer Array

- [`init(options:)`](init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`weakObjects()`](weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.
