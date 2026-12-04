---
title: "tagSchemes"
path: /documentation/foundation/nslinguistictagger/tagschemes
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tagschemes
kind: property
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# tagSchemes

*Instance Property*

Returns the tag schemes configured for this linguistic tagger. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md).

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
var tagSchemes: [NSLinguisticTagScheme] { get }
```

## See Also

### Getting the Tag Schemes

- [`availableTagSchemes(for:language:)`](availabletagschemes(for_language_)~5d96f5.md) — Returns the tag schemes available for a particular unit and language on the current device. *(deprecated)*
- [`availableTagSchemes(forLanguage:)`](availabletagschemes(forlanguage_)~214daf.md) — Returns the tag schemes available for a particular language on the current device. *(deprecated)*
