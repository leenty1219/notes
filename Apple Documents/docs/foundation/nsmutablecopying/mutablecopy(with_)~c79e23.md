---
title: "mutableCopy(with:)"
path: /documentation/foundation/nsmutablecopying/mutablecopy(with:)
url: https://developer.apple.com/documentation/foundation/nsmutablecopying/mutablecopy(with:)
kind: method
module: Foundation
platforms: "iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+"
---

# mutableCopy(with:)

*Instance Method*

Returns a new instance that’s a mutable copy of the receiver.

**Availability:** iOS 1.0+, iPadOS 1.0+, Mac Catalyst 1.0+, macOS 10.0+, tvOS 1.0+, visionOS 1.0+, watchOS 1.0+

```swift
func mutableCopy(with zone: NSZone? = nil) -> Any
```

## Parameters

- `zone`: This parameter is ignored. Memory zones are no longer used by Objective-C.

## Discussion

The returned object is implicitly retained by the sender, which is responsible for releasing it. The copy returned is mutable whether the original is mutable or not.

## See Also

### Related Documentation

- [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md) — Returns a new instance that’s a copy of the receiver.
- [Advanced Memory Management Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/MemoryMgmt/Articles/MemoryMgmt.html#//apple_ref/doc/uid/10000011i)
- [`mutableCopy()`](../../objectivec/nsobject-swift.class/mutablecopy().md) — Returns the object returned by `mutableCopy(with:)` where the zone is `nil`.
