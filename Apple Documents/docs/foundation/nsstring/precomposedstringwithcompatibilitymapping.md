---
title: "precomposedStringWithCompatibilityMapping"
path: /documentation/foundation/nsstring/precomposedstringwithcompatibilitymapping
url: https://developer.apple.com/documentation/foundation/nsstring/precomposedstringwithcompatibilitymapping
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# precomposedStringWithCompatibilityMapping

*Instance Property*

A string made by normalizing the receiver’s contents using the Unicode Normalization Form KC.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var precomposedStringWithCompatibilityMapping: String { get }
```

## See Also

### Normalizing Strings

- [`decomposedStringWithCanonicalMapping`](decomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form D.
- [`decomposedStringWithCompatibilityMapping`](decomposedstringwithcompatibilitymapping.md) — A string made by normalizing the receiver’s contents using the Unicode Normalization Form KD.
- [`precomposedStringWithCanonicalMapping`](precomposedstringwithcanonicalmapping.md) — A string made by normalizing the string’s contents using the Unicode Normalization Form C.
