---
title: "setCustomPronoun(_:forLanguage:)"
path: /documentation/foundation/morphology/setcustompronoun(_:forlanguage:)
url: https://developer.apple.com/documentation/foundation/morphology/setcustompronoun(_:forlanguage:)
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# setCustomPronoun(_:forLanguage:)

*Instance Method*

Sets a custom pronoun behavior for this morphology to apply to the given language.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
mutating func setCustomPronoun(_ pronoun: Morphology.CustomPronoun?, forLanguage language: String) throws
```

## Parameters

- `pronoun`: A [`Morphology.CustomPronoun`](custompronoun.md) instance for the morphology to use.
- `language`: The language the morphology should apply the custom pronoun to.

## Discussion

This method throws if the system doesn’t support custom pronouns for the given language, or if any of the required pronoun keys aren’t set.

## See Also

### Related Documentation

- [`isSupported(forLanguage:)`](custompronoun/issupported(forlanguage_)~d390e0.md) — Returns a Boolean value that indicates whether the given language supports setting custom pronouns. *(deprecated)*
- [`requiredKeys(forLanguage:)`](custompronoun/requiredkeys(forlanguage_)~783f07.md) — Returns a collection of the custom pronoun keys required by this language. *(deprecated)*

### Accessing Per-Language Features

- [`customPronoun(forLanguage:)`](custompronoun(forlanguage_)~707f4f.md) — Returns any custom pronoun behavior this morphology applies to the given language. *(deprecated)*
- [`Morphology.CustomPronoun`](custompronoun.md) — A custom pronoun behavior for use in a specific langauge. *(deprecated)*
