---
title: "init(dominantScript:languageMap:)"
path: /documentation/foundation/nsorthography/init(dominantscript:languagemap:)
url: https://developer.apple.com/documentation/foundation/nsorthography/init(dominantscript:languagemap:)
kind: init
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(dominantScript:languageMap:)

*Initializer*

Creates an orthography object with the specified dominant script and language map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(dominantScript script: String, languageMap map: [String : [String]])
```

## Parameters

- `script`: The dominant script.
- `map`: A dictionary mapping ISO 15924 script codes to arrays of BCP-47 language tags.

## Return Value

An orthography object initialized with the specified script and language map.

## Discussion

You typically use the [`defaultOrthography(forLanguage:)`](defaultorthography(forlanguage_)~f161a8.md) method to create orthography objects with automatic language mapping. Use this initializer only if you need to override the script associated with one or more languages.

## See Also

### Creating Orthography Objects

- [`defaultOrthography(forLanguage:)`](defaultorthography(forlanguage_)~f161a8.md) — Creates and returns an orthography object with the default language map for the specified language.
