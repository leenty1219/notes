---
title: "usesStrongWriteBarrier"
path: /documentation/foundation/nspointerfunctions/usesstrongwritebarrier
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/usesstrongwritebarrier
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# usesStrongWriteBarrier

*Instance Property*

Specifies whether, in a garbage collected environment, pointers should be assigned using a strong write barrier.

**Availability:** iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
var usesStrongWriteBarrier: Bool { get set }
```

## Discussion

If you use garbage collection, read and write barrier functions must be used when pointers are from memory scanned by the collector.

## See Also

### Memory Configuration

- [`acquireFunction`](acquirefunction.md) — The function used to acquire memory.
- [`relinquishFunction`](relinquishfunction.md) — The function used to relinquish memory.
- [`usesWeakReadAndWriteBarriers`](usesweakreadandwritebarriers.md) — Specifies whether, in a garbage collected environment, pointers should use weak read and write barriers. *(deprecated)*
