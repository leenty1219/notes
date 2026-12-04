---
title: "orthography(at:effectiveRange:)"
path: /documentation/foundation/nslinguistictagger/orthography(at:effectiverange:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/orthography(at:effectiverange:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# orthography(at:effectiveRange:)

*Instance Method*

Returns the orthography at the index and also returns the effective range.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func orthography(at charIndex: Int, effectiveRange: NSRangePointer?) -> NSOrthography?
```

## Parameters

- `charIndex`: The character index to begin examination.
- `effectiveRange`: An NSRangePointer that, upon completion, contains the range of the orthography containing `charIndex`.

## Return Value

The orthography for the location.

## See Also

### Determining the Dominant Language and Orthography

- [`dominantLanguage(for:)`](dominantlanguage(for_)~6f0628.md) — Returns the dominant language for the specified string. *(deprecated)*
- [`dominantLanguage`](dominantlanguage.md) — Returns the dominant language of the string set for the linguistic tagger. *(deprecated)*
- [`setOrthography(_:range:)`](setorthography(__range_)~169345.md) — Sets the orthography for the specified range. *(deprecated)*
