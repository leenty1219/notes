---
title: "defaultOrthography(forLanguage:)"
path: /documentation/foundation/nsorthography/defaultorthography(forlanguage:)
url: https://developer.apple.com/documentation/foundation/nsorthography/defaultorthography(forlanguage:)
kind: method
module: Foundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# defaultOrthography(forLanguage:)

*Type Method*

Creates and returns an orthography object with the default language map for the specified language.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func defaultOrthography(forLanguage language: String) -> Self
```

## Parameters

- `language`: A BCP-47 tag identifying the language.

## Discussion

This method automatically determines the script for the specified language. For example, the default orthography for the Hindi language has a language map with a single key, `"Deva"` (the ISO 15924 script code for Devanagari), that has a corresponding value of an array containing the element `"hi"` (the BCP-47 identifier for Hindi).

## See Also

### Creating Orthography Objects

- [`init(dominantScript:languageMap:)`](init(dominantscript_languagemap_)~cd3bf3.md) — Creates an orthography object with the specified dominant script and language map.
