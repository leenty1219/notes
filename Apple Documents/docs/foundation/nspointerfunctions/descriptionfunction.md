---
title: "descriptionFunction"
path: /documentation/foundation/nspointerfunctions/descriptionfunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/descriptionfunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# descriptionFunction

*Instance Property*

The function used to describe elements.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var descriptionFunction: ((UnsafeRawPointer) -> String?)? { get set }
```

## Discussion

This function is used by description methods for hash and map tables.

## See Also

### Personality Functions

- [`hashFunction`](hashfunction.md) — The hash function.
- [`isEqualFunction`](isequalfunction.md) — The function used to compare pointers.
- [`sizeFunction`](sizefunction.md) — The function used to determine the size of pointers.
