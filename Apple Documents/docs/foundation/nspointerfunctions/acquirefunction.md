---
title: "acquireFunction"
path: /documentation/foundation/nspointerfunctions/acquirefunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/acquirefunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# acquireFunction

*Instance Property*

The function used to acquire memory.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var acquireFunction: ((UnsafeRawPointer, ((UnsafeRawPointer) -> Int)?, ObjCBool) -> UnsafeMutableRawPointer)? { get set }
```

## Discussion

This specifies the function to use for copy-in operations.

## See Also

### Memory Configuration

- [`relinquishFunction`](relinquishfunction.md) — The function used to relinquish memory.
- [`usesStrongWriteBarrier`](usesstrongwritebarrier.md) — Specifies whether, in a garbage collected environment, pointers should be assigned using a strong write barrier. *(deprecated)*
- [`usesWeakReadAndWriteBarriers`](usesweakreadandwritebarriers.md) — Specifies whether, in a garbage collected environment, pointers should use weak read and write barriers. *(deprecated)*
