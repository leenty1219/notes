---
title: "allocWithZone:"
path: /documentation/objectivec/nsobject-swift.class/allocwithzone:
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/allocwithzone:
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# allocWithZone:

*Type Method*

Returns a new instance of the receiving class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) allocWithZone:(struct _NSZone *) zone;
```

## Parameters

- `zone`: This parameter is ignored.

## Return Value

A new instance of the receiver.

## Discussion

The `isa` instance variable of the new instance is initialized to a data structure that describes the class; memory for all other instance variables is set to `0`.

You must use an `init...` method to complete the initialization process. For example:

```objc
TheClass *newObject = [[TheClass allocWithZone:nil] init];
```

Do not override [`allocWithZone:`](allocwithzone_~acba62.md) to include any initialization code. Instead, class-specific versions of `init...` methods.

This method exists for historical reasons; memory zones are no longer used by Objective-C.

## See Also

### Creating, Copying, and Deallocating Objects

- [`alloc`](alloc.md) — Returns a new instance of the receiving class.
- [`init()`](init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`copy()`](copy().md) — Returns the object returned by `copy(with:)`.
- [`copyWithZone:`](copywithzone_~ba1423.md) — Returns the receiver.
- [`mutableCopy()`](mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.
- [`mutableCopyWithZone:`](mutablecopywithzone_~f163fd.md) — Returns the receiver.
- [`dealloc`](dealloc.md) — Deallocates the memory occupied by the receiver.
- [`new`](new.md) — Allocates a new instance of the receiving class, sends it an [`init()`](init().md) message, and returns the initialized object.
