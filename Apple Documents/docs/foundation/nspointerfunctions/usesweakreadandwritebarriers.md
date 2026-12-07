---
title: "usesWeakReadAndWriteBarriers"
path: /documentation/foundation/nspointerfunctions/usesweakreadandwritebarriers
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/usesweakreadandwritebarriers
kind: property
module: Foundation
platforms: "iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)"
---

# usesWeakReadAndWriteBarriers

*Instance Property*

Specifies whether, in a garbage collected environment, pointers should use weak read and write barriers.

**Availability:** iOS 2.0+ (deprecated 10.0), iPadOS 2.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.5+ (deprecated 10.12), tvOS 9.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 3.0)

```swift
var usesWeakReadAndWriteBarriers: Bool { get set }
```

## Discussion

If you use garbage collection, read and write barrier functions must be used when pointers are from memory scanned by the collector.

## See Also

### Memory Configuration

- [`acquireFunction`](acquirefunction.md) — The function used to acquire memory.
- [`relinquishFunction`](relinquishfunction.md) — The function used to relinquish memory.
- [`usesStrongWriteBarrier`](usesstrongwritebarrier.md) — Specifies whether, in a garbage collected environment, pointers should be assigned using a strong write barrier. *(deprecated)*
