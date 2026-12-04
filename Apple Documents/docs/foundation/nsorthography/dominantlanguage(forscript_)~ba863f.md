---
title: "dominantLanguage(forScript:)"
path: /documentation/foundation/nsorthography/dominantlanguage(forscript:)
url: https://developer.apple.com/documentation/foundation/nsorthography/dominantlanguage(forscript:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dominantLanguage(forScript:)

*Instance Method*

Returns the dominant language for the specified script.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func dominantLanguage(forScript script: String) -> String?
```

## Parameters

- `script`: The specified script.

## Discussion

The value of this property is a BCP-47 language tag, such as `"en"` or `"fr"`, that identifies the dominant language.

## See Also

### Determining Correspondences Between Languages and Scripts

- [`languageMap`](languagemap.md) — A dictionary that maps script tags to arrays of language tags.
- [`dominantLanguage`](dominantlanguage.md) — The first language in the list of languages for the dominant script.
- [`dominantScript`](dominantscript.md) — The dominant script for the text.
- [`languages(forScript:)`](languages(forscript_)~f69f3b.md) — Returns the list of languages for the specified script.
- [`allScripts`](allscripts.md) — The scripts appearing as keys in the language map.
- [`allLanguages`](alllanguages.md) — The languages appearing in values of the language map.
