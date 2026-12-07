---
title: "requiredKeysForLanguage:"
path: /documentation/foundation/nsmorphologycustompronoun/requiredkeysforlanguage:
url: https://developer.apple.com/documentation/foundation/nsmorphologycustompronoun/requiredkeysforlanguage:
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)"
---

# requiredKeysForLanguage:

*Type Method*

Returns a collection of the custom pronoun keys required by this language.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)

```occ
+ (NSArray<NSString *> *) requiredKeysForLanguage:(NSString *) language;
```

## Parameters

- `language`: The language to create a custom pronoun for.

## Return Value

The keys required for the given language.

## Discussion

If any of the required keys for a given language are unset, calling [`setCustomPronoun:forLanguage:error:`](../nsmorphology/setcustompronoun_forlanguage_error_~0afb43.md) for that language with an incomplete [`NSMorphologyCustomPronoun`](../nsmorphologycustompronoun.md) results in an error.

## See Also

### Assessing Custom Pronoun Support

- [`isSupportedForLanguage:`](issupportedforlanguage_~d5dbb4.md) — Returns a Boolean value that indicates whether the given language supports setting custom pronouns. *(deprecated)*
