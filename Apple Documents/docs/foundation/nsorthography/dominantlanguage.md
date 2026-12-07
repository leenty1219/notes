---
title: "dominantLanguage"
path: /documentation/foundation/nsorthography/dominantlanguage
url: https://developer.apple.com/documentation/foundation/nsorthography/dominantlanguage
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dominantLanguage

*Instance Property*

The first language in the list of languages for the dominant script.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var dominantLanguage: String { get }
```

## Discussion

The value of this property is a BCP-47 language tag, such as `"en"` or `"fr"`, that identifies the dominant language.

## See Also

### Determining Correspondences Between Languages and Scripts

- [`languageMap`](languagemap.md) — A dictionary that maps script tags to arrays of language tags.
- [`dominantScript`](dominantscript.md) — The dominant script for the text.
- [`dominantLanguage(forScript:)`](dominantlanguage(forscript_)~ba863f.md) — Returns the dominant language for the specified script.
- [`languages(forScript:)`](languages(forscript_)~f69f3b.md) — Returns the list of languages for the specified script.
- [`allScripts`](allscripts.md) — The scripts appearing as keys in the language map.
- [`allLanguages`](alllanguages.md) — The languages appearing in values of the language map.
