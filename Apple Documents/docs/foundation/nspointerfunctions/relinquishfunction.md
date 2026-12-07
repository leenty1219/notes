---
title: "relinquishFunction"
path: /documentation/foundation/nspointerfunctions/relinquishfunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/relinquishfunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# relinquishFunction

*Instance Property*

The function used to relinquish memory.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var relinquishFunction: ((UnsafeRawPointer, ((UnsafeRawPointer) -> Int)?) -> Void)? { get set }
```

## Discussion

This specifies the function to use when an item is removed from a table or pointer array.

## See Also

### Memory Configuration

- [`acquireFunction`](acquirefunction.md) — The function used to acquire memory.
- [`usesStrongWriteBarrier`](usesstrongwritebarrier.md) — Specifies whether, in a garbage collected environment, pointers should be assigned using a strong write barrier. *(deprecated)*
- [`usesWeakReadAndWriteBarriers`](usesweakreadandwritebarriers.md) — Specifies whether, in a garbage collected environment, pointers should use weak read and write barriers. *(deprecated)*
