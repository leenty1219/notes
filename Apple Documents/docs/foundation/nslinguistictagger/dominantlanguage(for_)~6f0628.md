---
title: "dominantLanguage(for:)"
path: /documentation/foundation/nslinguistictagger/dominantlanguage(for:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/dominantlanguage(for:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# dominantLanguage(for:)

*Type Method*

Returns the dominant language for the specified string.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
class func dominantLanguage(for string: String) -> String?
```

## Parameters

- `string`: The string for which the dominant language is determined.

## Return Value

The BCP-47 tag identifying the dominant language of the string, or the tag “und” if a specific language cannot be determined.

## Discussion

The [`dominantLanguage(for:)`](dominantlanguage(for_)~6f0628.md) method is a convenience method for creating a new linguistic tagger, setting the [`string`](string.md) property, and getting the [`dominantLanguage`](dominantlanguage.md) property. If you analyze the same string more than once, create a linguistic tagger object instead of calling the method, as shown in this example:

```swift
let text = "Die Kleinen haben friedlich zusammen gespielt."
NSLinguisticTagger.dominantLanguage(for: text) // "de"
```

In the example, the BCP-47 language tag “de” is returned as the dominant language, indicating that the text is in German.

## See Also

### Determining the Dominant Language and Orthography

- [`dominantLanguage`](dominantlanguage.md) — Returns the dominant language of the string set for the linguistic tagger. *(deprecated)*
- [`orthography(at:effectiveRange:)`](orthography(at_effectiverange_)~83e733.md) — Returns the orthography at the index and also returns the effective range. *(deprecated)*
- [`setOrthography(_:range:)`](setorthography(__range_)~169345.md) — Sets the orthography for the specified range. *(deprecated)*
