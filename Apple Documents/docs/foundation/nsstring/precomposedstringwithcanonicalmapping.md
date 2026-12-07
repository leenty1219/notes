---
title: "precomposedStringWithCanonicalMapping"
path: /documentation/foundation/nsstring/precomposedstringwithcanonicalmapping
url: https://developer.apple.com/documentation/foundation/nsstring/precomposedstringwithcanonicalmapping
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# precomposedStringWithCanonicalMapping

*Instance Property*

A string made by normalizing the string’s contents using the Unicode Normalization Form C.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var precomposedStringWithCanonicalMapping: String { get }
```

## See Also

### Normalizing Strings

- [`decomposedStringWithCanonicalMapping`](decomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form D.
- [`decomposedStringWithCompatibilityMapping`](decomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KD.
- [`precomposedStringWithCompatibilityMapping`](precomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KC.
