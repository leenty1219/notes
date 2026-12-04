---
title: "isSupported(forLanguage:)"
path: /documentation/foundation/morphology/custompronoun/issupported(forlanguage:)
url: https://developer.apple.com/documentation/foundation/morphology/custompronoun/issupported(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# isSupported(forLanguage:)

*Type Method*

Returns a Boolean value that indicates whether the given language supports setting custom pronouns.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
static func isSupported(forLanguage language: String) -> Bool
```

## Parameters

- `language`: The language to query.

## Return Value

`true` if the language supports custom pronouns; otherwise, `false`.

## Discussion

If this value is `false` for a given language, calling [`setCustomPronoun(_:forLanguage:)`](../setcustompronoun(__forlanguage_)~21a806.md) for that language throws an error.

## See Also

### Assessing Custom Pronoun Support

- [`requiredKeys(forLanguage:)`](requiredkeys(forlanguage_)~783f07.md) — Returns a collection of the custom pronoun keys required by this language. *(deprecated)*
