---
title: "isSupportedForLanguage:"
path: /documentation/foundation/nsmorphologycustompronoun/issupportedforlanguage:
url: https://developer.apple.com/documentation/foundation/nsmorphologycustompronoun/issupportedforlanguage:
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)"
---

# isSupportedForLanguage:

*Type Method*

Returns a Boolean value that indicates whether the given language supports setting custom pronouns.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 8.0+ (deprecated 10.0)

```occ
+ (BOOL) isSupportedForLanguage:(NSString *) language;
```

## Parameters

- `language`: The language to query.

## Return Value

`true` if the language supports custom pronouns; otherwise, `false`.

## See Also

### Assessing Custom Pronoun Support

- [`requiredKeysForLanguage:`](requiredkeysforlanguage_~065fc9.md) — Returns a collection of the custom pronoun keys required by this language. *(deprecated)*
