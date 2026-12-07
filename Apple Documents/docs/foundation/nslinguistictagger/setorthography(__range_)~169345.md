---
title: "setOrthography(_:range:)"
path: /documentation/foundation/nslinguistictagger/setorthography(_:range:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/setorthography(_:range:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# setOrthography(_:range:)

*Instance Method*

Sets the orthography for the specified range.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func setOrthography(_ orthography: NSOrthography?, range: NSRange)
```

## Parameters

- `orthography`: The orthography.
- `range`: The range.

## Discussion

If the orthography of the linguistic tagger is not set, it will determine it automatically from the contents of the text.  You should call this method only if you  know the orthography of the text by some other means.

## See Also

### Determining the Dominant Language and Orthography

- [`dominantLanguage(for:)`](dominantlanguage(for_)~6f0628.md) — Returns the dominant language for the specified string. *(deprecated)*
- [`dominantLanguage`](dominantlanguage.md) — Returns the dominant language of the string set for the linguistic tagger. *(deprecated)*
- [`orthography(at:effectiveRange:)`](orthography(at_effectiverange_)~83e733.md) — Returns the orthography at the index and also returns the effective range. *(deprecated)*
