---
title: "hashFunction"
path: /documentation/foundation/nspointerfunctions/hashfunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/hashfunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hashFunction

*Instance Property*

The hash function.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hashFunction: ((UnsafeRawPointer, ((UnsafeRawPointer) -> Int)?) -> Int)? { get set }
```

## See Also

### Personality Functions

- [`isEqualFunction`](isequalfunction.md) — The function used to compare pointers.
- [`sizeFunction`](sizefunction.md) — The function used to determine the size of pointers.
- [`descriptionFunction`](descriptionfunction.md) — The function used to describe elements.
