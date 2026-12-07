---
title: "copyWithZone:"
path: /documentation/objectivec/nsobject-swift.class/copywithzone:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/copywithzone:
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# copyWithZone:

*Type Method*

Returns the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (id) copyWithZone:(struct _NSZone *) zone;
```

## Parameters

- `zone`: This argument is ignored.

## Return Value

The receiver.

## Discussion

This method exists so class objects can be used in situations where you need an object that conforms to the [`NSCopying`](../../foundation/nscopying.md) protocol. For example, this method lets you use a class object as a key to an `NSDictionary` object. You should not override this method.

## See Also

### Creating, Copying, and Deallocating Objects

- [`alloc`](alloc.md) — Returns a new instance of the receiving class.
- [`allocWithZone:`](allocwithzone_~acba62.md) — Returns a new instance of the receiving class.
- [`init()`](init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`copy()`](copy().md) — Returns the object returned by `copy(with:)`.
- [`mutableCopy()`](mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.
- [`mutableCopyWithZone:`](mutablecopywithzone_~f163fd.md) — Returns the receiver.
- [`dealloc`](dealloc.md) — Deallocates the memory occupied by the receiver.
- [`new`](new.md) — Allocates a new instance of the receiving class, sends it an [`init()`](init().md) message, and returns the initialized object.
