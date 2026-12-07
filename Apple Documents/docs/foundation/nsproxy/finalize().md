---
title: "finalize()"
path: /documentation/foundation/nsproxy/finalize()
url: https://developer.apple.com/documentation/foundation/nsproxy/finalize()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# finalize()

*Instance Method*

The garbage collector invokes this method on the receiver before disposing of the memory it uses.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func finalize()
```

## Discussion

This method behaves as described in the `NSObject` class specification under the [`finalize()`](../../objectivec/nsobject-swift.class/finalize().md) instance method. Note that a `finalize` method must be thread-safe.

## See Also

### Related Documentation

- [`dealloc()`](dealloc().md) — Deallocates the memory occupied by the receiver.
