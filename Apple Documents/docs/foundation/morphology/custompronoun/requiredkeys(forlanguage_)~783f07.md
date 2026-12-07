---
title: "requiredKeys(forLanguage:)"
path: /documentation/foundation/morphology/custompronoun/requiredkeys(forlanguage:)
url: https://developer.apple.com/documentation/foundation/morphology/custompronoun/requiredkeys(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# requiredKeys(forLanguage:)

*Type Method*

Returns a collection of the custom pronoun keys required by this language.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
static func requiredKeys(forLanguage language: String) -> [PartialKeyPath<Morphology.CustomPronoun>]
```

## Parameters

- `language`: The language to create a custom pronoun for.

## Return Value

The keys required for the given language.

## Discussion

If any of the required keys for a given language are unset, calling [`setCustomPronoun(_:forLanguage:)`](../setcustompronoun(__forlanguage_)~21a806.md) for that language with an incomplete [`Morphology.CustomPronoun`](../custompronoun.md) instance throws an error.

## See Also

### Assessing Custom Pronoun Support

- [`isSupported(forLanguage:)`](issupported(forlanguage_)~d390e0.md) — Returns a Boolean value that indicates whether the given language supports setting custom pronouns. *(deprecated)*
