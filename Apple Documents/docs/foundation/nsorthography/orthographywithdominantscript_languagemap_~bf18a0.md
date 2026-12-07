---
title: "orthographyWithDominantScript:languageMap:"
path: /documentation/foundation/nsorthography/orthographywithdominantscript:languagemap:
url: https://developer.apple.com/documentation/foundation/nsorthography/orthographywithdominantscript:languagemap:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# orthographyWithDominantScript:languageMap:

*Type Method*

Creates and returns an orthography object with the specified dominant script and language map.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) orthographyWithDominantScript:(NSString *) script languageMap:(NSDictionary<NSString *,NSArray<NSString *> *> *) map;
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
- [`init(dominantScript:languageMap:)`](init(dominantscript_languagemap_)~cd3bf3.md) — Creates an orthography object with the specified dominant script and language map.
