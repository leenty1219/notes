---
title: "init(nonretainedObject:)"
path: /documentation/foundation/nsvalue/init(nonretainedobject:)
url: https://developer.apple.com/documentation/foundation/nsvalue/init(nonretainedobject:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(nonretainedObject:)

*Initializer*

Creates a value object containing the specified object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(nonretainedObject anObject: Any?)
```

## Parameters

- `anObject`: The value for the new object.

## Return Value

A new value object that contains `anObject`.

## Discussion

This method is equivalent to invoking [`init(_:withObjCType:)`](init(__withobjctype_)~c6670d.md) in this manner:

```objc
NSValue *theValue = [NSValue value:&anObject withObjCType:@encode(void *)];
```

This method is useful if you want to add an object to a [Collection](https://developer.apple.com/library/archive/documentation/General/Conceptual/DevPedia-CocoaCore/Collection.html#//apple_ref/doc/uid/TP40008195-CH10) but don’t want the collection to create a strong reference to it.

## See Also

### Working with Pointer and Object Values

- [`init(pointer:)`](init(pointer_)~4dbea4.md) — Creates a value object containing the specified pointer.
- [`pointerValue`](pointervalue.md) — Returns the value as an untyped pointer.
- [`nonretainedObjectValue`](nonretainedobjectvalue.md) — The value as a non-retained pointer to an object.
