---
title: "nonretainedObjectValue"
path: /documentation/foundation/nsvalue/nonretainedobjectvalue
url: https://developer.apple.com/documentation/foundation/nsvalue/nonretainedobjectvalue
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# nonretainedObjectValue

*Instance Property*

The value as a non-retained pointer to an object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var nonretainedObjectValue: Any? { get }
```

## Discussion

If the value was not created to hold a pointer-sized data item, the result is undefined.

## See Also

### Working with Pointer and Object Values

- [`init(pointer:)`](init(pointer_)~4dbea4.md) — Creates a value object containing the specified pointer.
- [`init(nonretainedObject:)`](init(nonretainedobject_)~3a58eb.md) — Creates a value object containing the specified object.
- [`pointerValue`](pointervalue.md) — Returns the value as an untyped pointer.
