---
title: "customPronounForLanguage:"
path: /documentation/foundation/nsmorphology/custompronounforlanguage:
url: https://developer.apple.com/documentation/foundation/nsmorphology/custompronounforlanguage:
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)"
---

# customPronounForLanguage:

*Instance Method*

Returns any custom pronoun behavior this morphology applies to the given language.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)

```occ
- (NSMorphologyCustomPronoun *) customPronounForLanguage:(NSString *) language;
```

## Parameters

- `language`: The language to query for any custom pronoun behavior.

## Return Value

A [`NSMorphologyCustomPronoun`](../nsmorphologycustompronoun.md) behavior this morphology uses for the given language, or `nil` if the morphology doesn’t have a custom pronoun behavior set.

## See Also

### Accessing Per-Language Features

- [`setCustomPronoun:forLanguage:error:`](setcustompronoun_forlanguage_error_~0afb43.md) — Sets a custom pronoun behavior for this morphology to apply to the given language. *(deprecated)*
- [`NSMorphologyCustomPronoun`](../nsmorphologycustompronoun.md) — A custom pronoun behavior for use in a specific langauge. *(deprecated)*
