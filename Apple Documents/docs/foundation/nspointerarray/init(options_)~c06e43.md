---
title: "init(options:)"
path: /documentation/foundation/nspointerarray/init(options:)
url: https://developer.apple.com/documentation/foundation/nspointerarray/init(options:)
kind: init
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(options:)

*Initializer*

Initializes the receiver to use the given options.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(options: NSPointerFunctions.Options = [])
```

## Parameters

- `options`: The pointer functions options for the new instance.

## Return Value

The receiver, initialized to use the given options.

## See Also

### Related Documentation

- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)

### Creating and Initializing a New Pointer Array

- [`init(pointerFunctions:)`](init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
- [`weakObjects()`](weakobjects().md) — Returns a new pointer array that maintains weak references to its elements.
