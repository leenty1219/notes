---
title: "init(pointer:)"
path: /documentation/foundation/nsvalue/init(pointer:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(pointer:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(pointer:)

*Initializer*

Creates a value object containing the specified pointer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(pointer: UnsafeRawPointer?)
```

## Parameters

- `pointer`: The value for the new object.

## Return Value

A new value object that contains `aPointer`.

## Discussion

This method is equivalent to invoking [`init(_:withObjCType:)`](init(__withobjctype_)~c6670d.md) in this manner:

```objc
NSValue *theValue = [NSValue value:&aPointer withObjCType:@encode(void *)];
```

This method does not copy the contents of `aPointer`, so you must not to free the memory at the pointer destination while the [`NSValue`](../nsvalue.md) object exists. [`NSData`](../nsdata.md) objects may be more suited for arbitrary pointers than [`NSValue`](../nsvalue.md) objects.

## See Also

### Working with Pointer and Object Values

- [`init(nonretainedObject:)`](init(nonretainedobject_)~3a58eb.md) — Creates a value object containing the specified object.
- [`pointerValue`](pointervalue.md) — Returns the value as an untyped pointer.
- [`nonretainedObjectValue`](nonretainedobjectvalue.md) — The value as a non-retained pointer to an object.
