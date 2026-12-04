---
title: "pointerValue"
path: /documentation/foundation/nsvalue/pointervalue
url: https://developer.apple.com/documentation/foundation/nsvalue/pointervalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pointerValue

*Instance Property*

Returns the value as an untyped pointer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var pointerValue: UnsafeMutableRawPointer? { get }
```

## Return Value

The value as a pointer to void. If the value object was not created to hold a pointer-sized data item, the result is undefined.

## See Also

### Working with Pointer and Object Values

- [`init(pointer:)`](init(pointer_)~4dbea4.md) — Creates a value object containing the specified pointer.
- [`init(nonretainedObject:)`](init(nonretainedobject_)~3a58eb.md) — Creates a value object containing the specified object.
- [`nonretainedObjectValue`](nonretainedobjectvalue.md) — The value as a non-retained pointer to an object.
