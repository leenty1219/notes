---
title: "languageMap"
path: /documentation/foundation/nsorthography/languagemap
url: https://developer.apple.com/documentation/foundation/nsorthography/languagemap
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# languageMap

*Instance Property*

A dictionary that maps script tags to arrays of language tags.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var languageMap: [String : [String]] { get }
```

## Discussion

The dictionary’s keys are ISO 15924 script codes (such as `"Latn"` or `"Cyrl"`) and its values are arrays of BCP-47 language tags (such as `"en"`, `"fr"`, or `"de"`).

## See Also

### Determining Correspondences Between Languages and Scripts

- [`dominantLanguage`](dominantlanguage.md) — The first language in the list of languages for the dominant script.
- [`dominantScript`](dominantscript.md) — The dominant script for the text.
- [`dominantLanguage(forScript:)`](dominantlanguage(forscript_)~ba863f.md) — Returns the dominant language for the specified script.
- [`languages(forScript:)`](languages(forscript_)~f69f3b.md) — Returns the list of languages for the specified script.
- [`allScripts`](allscripts.md) — The scripts appearing as keys in the language map.
- [`allLanguages`](alllanguages.md) — The languages appearing in values of the language map.
