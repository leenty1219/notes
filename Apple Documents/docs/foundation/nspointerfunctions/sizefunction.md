---
title: "sizeFunction"
path: /documentation/foundation/nspointerfunctions/sizefunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/sizefunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sizeFunction

*Instance Property*

The function used to determine the size of pointers.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var sizeFunction: ((UnsafeRawPointer) -> Int)? { get set }
```

## Discussion

This function is used for copy-in operations (unless the collection has an object personality).

## See Also

### Personality Functions

- [`hashFunction`](hashfunction.md) — The hash function.
- [`isEqualFunction`](isequalfunction.md) — The function used to compare pointers.
- [`descriptionFunction`](descriptionfunction.md) — The function used to describe elements.
