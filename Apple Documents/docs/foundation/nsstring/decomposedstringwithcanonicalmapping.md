---
title: "decomposedStringWithCanonicalMapping"
path: /documentation/foundation/nsstring/decomposedstringwithcanonicalmapping
url: https://developer.apple.com/documentation/foundation/nsstring/decomposedstringwithcanonicalmapping
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# decomposedStringWithCanonicalMapping

*Instance Property*

A string made by normalizing the string’s contents using the Unicode Normalization Form D.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var decomposedStringWithCanonicalMapping: String { get }
```

## See Also

### Normalizing Strings

- [`decomposedStringWithCompatibilityMapping`](decomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KD.
- [`precomposedStringWithCanonicalMapping`](precomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form C.
- [`precomposedStringWithCompatibilityMapping`](precomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KC.
