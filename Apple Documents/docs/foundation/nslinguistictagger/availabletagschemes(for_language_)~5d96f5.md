---
title: "availableTagSchemes(for:language:)"
path: /documentation/foundation/nslinguistictagger/availabletagschemes(for:language:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/availabletagschemes(for:language:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# availableTagSchemes(for:language:)

*Type Method*

Returns the tag schemes available for a particular unit and language on the current device.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
class func availableTagSchemes(for unit: NSLinguisticTaggerUnit, language: String) -> [NSLinguisticTagScheme]
```

## Parameters

- `unit`: The linguistic unit. For possible values, see [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md).
- `language`: A BCP-47 tag identifying the language. For example, “en” for English or  “zh-Hans” for Chinese written using the Simplified Chinese script.

## Return Value

The supported tag schemes. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md).

## See Also

### Getting the Tag Schemes

- [`availableTagSchemes(forLanguage:)`](availabletagschemes(forlanguage_)~214daf.md) — Returns the tag schemes available for a particular language on the current device. *(deprecated)*
- [`tagSchemes`](tagschemes.md) — Returns the tag schemes configured for this linguistic tagger. For possible values, see [`NSLinguisticTagScheme`](../nslinguistictagscheme.md). *(deprecated)*
