---
title: "isEqualFunction"
path: /documentation/foundation/nspointerfunctions/isequalfunction
url: https://developer.apple.com/documentation/foundation/nspointerfunctions/isequalfunction
kind: property
module: Foundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqualFunction

*Instance Property*

The function used to compare pointers.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isEqualFunction: ((UnsafeRawPointer, UnsafeRawPointer, ((UnsafeRawPointer) -> Int)?) -> ObjCBool)? { get set }
```

## See Also

### Personality Functions

- [`hashFunction`](hashfunction.md) — The hash function.
- [`sizeFunction`](sizefunction.md) — The function used to determine the size of pointers.
- [`descriptionFunction`](descriptionfunction.md) — The function used to describe elements.
