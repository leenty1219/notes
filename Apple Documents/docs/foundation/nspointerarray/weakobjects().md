---
title: "weakObjects()"
path: /documentation/foundation/nspointerarray/weakobjects()
url: https://developer.apple.com/documentation/foundation/nspointerarray/weakobjects()
kind: method
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# weakObjects()

*Type Method*

Returns a new pointer array that maintains weak references to its elements.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func weakObjects() -> NSPointerArray
```

## Return Value

A new pointer array that maintains weak references to its elements.

## See Also

### Creating and Initializing a New Pointer Array

- [`init(options:)`](init(options_)~c06e43.md) — Initializes the receiver to use the given options.
- [`init(pointerFunctions:)`](init(pointerfunctions_)~3c3899.md) — Initializes the receiver to use the given functions.
- [`strongObjects()`](strongobjects().md) — Returns a new pointer array that maintains strong references to its elements.
