---
title: "dominantLanguage"
path: /documentation/foundation/nslinguistictagger/dominantlanguage
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/dominantlanguage
kind: property
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# dominantLanguage

*Instance Property*

Returns the dominant language of the string set for the linguistic tagger.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
var dominantLanguage: String? { get }
```

## Return Value

The BCP-47 tag identifying the dominant language of the string, or the tag “und” if a specific language cannot be determined.

## Discussion

If you want to know the dominant language of a string that you’re analyzing with a linguistic tagger (for example, identifying part of speech for each word), specify the [`language`](../nslinguistictagscheme/language.md) tag scheme in the initializer. After you set the [`string`](string.md) property of the linguistic tagger, the dominant language can be determined with the [`dominantLanguage`](dominantlanguage.md) property, as shown in this example:

```swift
let text = "Die Kleinen haben friedlich zusammen gespielt."
let tagger = NSLinguisticTagger(tagSchemes: [.language], options: 0)
tagger.string = text
tagger.dominantLanguage // "de"
```

In the example, the BCP-47 language tag “de” is returned as the dominant language, indicating that the text is in German.

## See Also

### Determining the Dominant Language and Orthography

- [`dominantLanguage(for:)`](dominantlanguage(for_)~6f0628.md) — Returns the dominant language for the specified string. *(deprecated)*
- [`orthography(at:effectiveRange:)`](orthography(at_effectiverange_)~83e733.md) — Returns the orthography at the index and also returns the effective range. *(deprecated)*
- [`setOrthography(_:range:)`](setorthography(__range_)~169345.md) — Sets the orthography for the specified range. *(deprecated)*
