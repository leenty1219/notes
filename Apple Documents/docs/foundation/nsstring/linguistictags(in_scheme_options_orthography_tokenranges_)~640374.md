---
title: "linguisticTags(in:scheme:options:orthography:tokenRanges:)"
path: /documentation/foundation/nsstring/linguistictags(in:scheme:options:orthography:tokenranges:)
url: https://developer.apple.com/documentation/foundation/nsstring/linguistictags(in:scheme:options:orthography:tokenranges:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# linguisticTags(in:scheme:options:orthography:tokenRanges:)

*Instance Method*

Returns an array of linguistic tags for the specified range and requested tags within the receiving string.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func linguisticTags(in range: NSRange, scheme: NSLinguisticTagScheme, options: NSLinguisticTagger.Options = [], orthography: NSOrthography?, tokenRanges: AutoreleasingUnsafeMutablePointer<NSArray?>?) -> [NSLinguisticTag]
```

## Parameters

- `range`: The range of the string to analyze.
- `scheme`: The tag scheme to use. See Linguistic Tag Schemes for supported values.
- `options`: The linguistic tagger options to use. See [`NSLinguisticTagger.Options`](../nslinguistictagger/options.md) for the constants. These constants can be combined using the C-Bitwise OR operator.
- `orthography`: The orthography of the string. If `nil`, the linguistic tagger will attempt to determine the orthography from the string content.
- `tokenRanges`: An array returned by-reference containing the token ranges of the linguistic tags wrapped in `NSValue` objects.

## Return Value

Returns an array containing the linguistic tags for the `tokenRanges` within the receiving string.

## Discussion

This is a convenience method.  It is the equivalent of creating an instance of [`NSLinguisticTagger`](../nslinguistictagger.md), specifying the receiver as the string to be analyzed, and the orthography (or `nil`) and then invoking the [`NSLinguisticTagger`](../nslinguistictagger.md) method or [`linguisticTags(in:scheme:options:orthography:tokenRanges:)`](linguistictags(in_scheme_options_orthography_tokenranges_)~640374.md).

## See Also

### Performing Linguistic Analysis

- [`enumerateLinguisticTags(in:scheme:options:orthography:using:)`](enumeratelinguistictags(in_scheme_options_orthography_using_)~7904f7.md) — Performs linguistic analysis on the specified string by enumerating the specific range of the string, providing the Block with the located tags. *(deprecated)*
- [`NSString.EnumerationOptions`](enumerationoptions.md) — Constants to specify kinds of substrings and styles of enumeration.
