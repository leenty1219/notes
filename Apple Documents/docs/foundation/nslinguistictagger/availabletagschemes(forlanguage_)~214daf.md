---
title: "availableTagSchemes(forLanguage:)"
path: /documentation/foundation/nslinguistictagger/availabletagschemes(forlanguage:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/availabletagschemes(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# availableTagSchemes(forLanguage:)

*Type Method*

Returns the tag schemes available for a particular language on the current device.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
class func availableTagSchemes(forLanguage language: String) -> [NSLinguisticTagScheme]
```

## Parameters

- `language`: A BCP-47 tag identifying the language. For example, “en” for English or  “zh-Hans” for Chinese written using the Simplified Chinese script.

## Return Value

The available tag schemes. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md).

## Discussion

This is a convenience method for calling the [`availableTagSchemes(for:language:)`](availabletagschemes(for_language_)~5d96f5.md), passing [`NSLinguisticTaggerUnit.word`](../nslinguistictaggerunit/word.md) as the linguistic unit.

## See Also

### Getting the Tag Schemes

- [`availableTagSchemes(for:language:)`](availabletagschemes(for_language_)~5d96f5.md) — Returns the tag schemes available for a particular unit and language on the current device. *(deprecated)*
- [`tagSchemes`](tagschemes.md) — Returns the tag schemes configured for this linguistic tagger. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md). *(deprecated)*
