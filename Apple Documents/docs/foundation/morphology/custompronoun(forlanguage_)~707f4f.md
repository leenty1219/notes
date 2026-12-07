---
title: "customPronoun(forLanguage:)"
path: /documentation/foundation/morphology/custompronoun(forlanguage:)
url: https://developer.apple.com/documentation/foundation/morphology/custompronoun(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# customPronoun(forLanguage:)

*Instance Method*

Returns any custom pronoun behavior this morphology applies to the given language.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
func customPronoun(forLanguage language: String) -> Morphology.CustomPronoun?
```

## Parameters

- `language`: The language to query for any custom pronoun behavior.

## Return Value

A [`Morphology.CustomPronoun`](custompronoun.md) behavior this morphology uses for the given language, or `nil` if the morphology doesn’t have a custom pronoun behavior set.

## See Also

### Accessing Per-Language Features

- [`setCustomPronoun(_:forLanguage:)`](setcustompronoun(__forlanguage_)~21a806.md) — Sets a custom pronoun behavior for this morphology to apply to the given language. *(deprecated)*
- [`Morphology.CustomPronoun`](custompronoun.md) — A custom pronoun behavior for use in a specific langauge. *(deprecated)*
