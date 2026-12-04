---
title: "copy(with:)"
path: /documentation/foundation/nscopying/copy(with:)
url: https://developer.apple.com/documentation/foundation/nscopying/copy(with:)
kind: method
module: Foundation
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+"
---

# copy(with:)

*Instance Method*

Returns a new instance that’s a copy of the receiver.

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+

```swift
func copy(with zone: NSZone? = nil) -> Any
```

## Parameters

- `zone`: This parameter is ignored. Memory zones are no longer used by Objective-C.

## Discussion

The returned object is implicitly retained by the sender, who is responsible for releasing it. The copy returned is immutable if the consideration “immutable vs. mutable” applies to the receiving object; otherwise the exact nature of the copy is determined by the class.

## See Also

### Related Documentation

- [`mutableCopy(with:)`](../nsmutablecopying/mutablecopy(with_)~c79e23.md) — Returns a new instance that’s a mutable copy of the receiver.
- [`copy()`](../../objectivec/nsobject-swift.class/copy().md) — Returns the object returned by `copy(with:)`.
- [Advanced Memory Management Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/MemoryMgmt/Articles/MemoryMgmt.html#//apple_ref/doc/uid/10000011i)
