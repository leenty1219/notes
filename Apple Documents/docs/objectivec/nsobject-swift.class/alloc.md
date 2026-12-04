---
title: "alloc"
path: /documentation/objectivec/nsobject-swift.class/alloc
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/alloc
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# alloc

*Type Method*

Returns a new instance of the receiving class.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```occ
+ (instancetype) alloc;
```

## Return Value

A new instance of the receiver.

## Discussion

This is an instance variable of the new instance that is initialized to a data structure describing the class; memory for all other instance variables is set to `0`.

You must use an `init...` method to complete the initialization process. For example:

```objc
TheClass *newObject = [[TheClass alloc] init];
```

Do not override [`alloc`](alloc.md) to include initialization code. Instead, implement class-specific versions of `init...` methods.

For historical reasons, [`alloc`](alloc.md) invokes [`allocWithZone:`](allocwithzone_~acba62.md).

## See Also

### Creating, Copying, and Deallocating Objects

- [`allocWithZone:`](allocwithzone_~acba62.md) — Returns a new instance of the receiving class.
- [`init()`](init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`copy()`](copy().md) — Returns the object returned by `copy(with:)`.
- [`copyWithZone:`](copywithzone_~ba1423.md) — Returns the receiver.
- [`mutableCopy()`](mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.
- [`mutableCopyWithZone:`](mutablecopywithzone_~f163fd.md) — Returns the receiver.
- [`dealloc`](dealloc.md) — Deallocates the memory occupied by the receiver.
- [`new`](new.md) — Allocates a new instance of the receiving class, sends it an [`init()`](init().md) message, and returns the initialized object.
