---
title: "copy()"
path: /documentation/objectivec/nsobject-swift.class/copy()
url: https://developer.apple.com/documentation/objectivec/nsobject-swift.class/copy()
kind: method
module: Objective-C Runtime
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# copy()

*Instance Method*

Returns the object returned by `copy(with:)`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
func copy() -> Any
```

## Return Value

The object returned by the [`NSCopying`](../../foundation/nscopying.md) protocol method [`copy(with:)`](../../foundation/nscopying/copy(with_)~ded7d4.md),.

## Discussion

This is a convenience method for classes that adopt the [`NSCopying`](../../foundation/nscopying.md) protocol. An exception is raised if there is no implementation for [`copy(with:)`](../../foundation/nscopying/copy(with_)~ded7d4.md).

`NSObject` does not itself support the [`NSCopying`](../../foundation/nscopying.md) protocol. Subclasses must support the protocol and implement the [`copy(with:)`](../../foundation/nscopying/copy(with_)~ded7d4.md) method. A subclass version of the [`copy(with:)`](../../foundation/nscopying/copy(with_)~ded7d4.md) method should send the message to `super` first, to incorporate its implementation, unless the subclass descends directly from `NSObject`.

## See Also

### Creating, Copying, and Deallocating Objects

- [`init()`](init().md) — Implemented by subclasses to initialize a new object (the receiver) immediately after memory for it has been allocated.
- [`mutableCopy()`](mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.
