---
title: "mutableCopy()"
path: /documentation/objectivec/nsobject-swift.class/mutablecopy()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/mutablecopy()
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# mutableCopy()

*Instance Method*

Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func mutableCopy() -> Any
```

## Return Value

The object returned by the [`NSMutableCopying`](../../foundation/nsmutablecopying.md) protocol method [`mutableCopy(with:)`](../../foundation/nsmutablecopying/mutablecopy(with_)~c79e23.md), where the zone is `nil`.

## Discussion

This is a convenience method for classes that adopt the [`NSMutableCopying`](../../foundation/nsmutablecopying.md) protocol. An exception is raised if there is no implementation for [`mutableCopy(with:)`](../../foundation/nsmutablecopying/mutablecopy(with_)~c79e23.md).

## See Also

### Creating, Copying, and Deallocating Objects

- [`init()`](init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`copy()`](copy().md) — Returns the object returned by `copy(with:)`.
