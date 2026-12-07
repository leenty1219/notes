---
title: "objectPersonality"
path: /documentation/foundation/nspointerfunctions/options/objectpersonality
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/options/objectpersonality
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# objectPersonality

*Type Property*

Use `hash` and `isEqual` methods for hashing and equality comparisons, use the `description` method for a description.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var objectPersonality: NSPointerFunctions.Options { get }
```

## Discussion

This is the default personality value.

As a special case, if you do not use garbage collection and specify this value in conjunction with [`strongMemory`](strongmemory.md) then the `NSPointerFunctions` object uses `retain` and `release`.

## See Also

### Personality Options

- [`cStringPersonality`](cstringpersonality.md) — Use a string hash and `strcmp`; C-string ‘`%s`’ style description.
- [`integerPersonality`](integerpersonality.md) — Use unshifted value as hash and equality.
- [`objectPointerPersonality`](objectpointerpersonality.md) — Use shifted pointer for the hash value and direct comparison to determine equality; use the `description` method for a description.
- [`opaquePersonality`](opaquepersonality.md) — Use shifted pointer for the hash value and direct comparison to determine equality.
- [`structPersonality`](structpersonality.md) — Use a memory hash and `memcmp` (using a size function that you must set—see [`sizeFunction`](../sizefunction.md)).
- [`NSMapTableObjectPointerPersonality`](../../nsmaptableobjectpointerpersonality.md) — Equivalent to [`objectPointerPersonality`](objectpointerpersonality.md).
