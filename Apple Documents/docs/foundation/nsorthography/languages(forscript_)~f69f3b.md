---
title: "languages(forScript:)"
path: /documentation/foundation/nsorthography/languages(forscript:)
url: https://developer.apple.com/documentation/foundation/nsorthography/languages(forscript:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# languages(forScript:)

*Instance Method*

Returns the list of languages for the specified script.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func languages(forScript script: String) -> [String]?
```

## Parameters

- `script`: The specified script.

## Discussion

The value of this property is an array of BCP-47 language tags, such as `"en"` or `"fr"`, that identify the languages.

## See Also

### Determining Correspondences Between Languages and Scripts

- [`languageMap`](languagemap.md) — A dictionary that maps script tags to arrays of language tags.
- [`dominantLanguage`](dominantlanguage.md) — The first language in the list of languages for the dominant script.
- [`dominantScript`](dominantscript.md) — The dominant script for the text.
- [`dominantLanguage(forScript:)`](dominantlanguage(forscript_)~ba863f.md) — Returns the dominant language for the specified script.
- [`allScripts`](allscripts.md) — The scripts appearing as keys in the language map.
- [`allLanguages`](alllanguages.md) — The languages appearing in values of the language map.
