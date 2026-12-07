---
title: "dealloc()"
path: /documentation/foundation/nsproxy/dealloc()
url: https://developer.apple.com/documentation/foundation/nsproxy/dealloc()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dealloc()

*Instance Method*

Deallocates the memory occupied by the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dealloc()
```

## Discussion

This method behaves as described in the `NSObject` class specification under the [`dealloc`](../../objectivec/nsobject-swift.class/dealloc.md) instance method.

## See Also

### Related Documentation

- [`finalize()`](finalize().md) — The garbage collector invokes this method on the receiver before disposing of the memory it uses.
