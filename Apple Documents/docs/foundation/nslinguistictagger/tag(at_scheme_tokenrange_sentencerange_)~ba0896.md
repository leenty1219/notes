---
title: "tag(at:scheme:tokenRange:sentenceRange:)"
path: /documentation/foundation/nslinguistictagger/tag(at:scheme:tokenrange:sentencerange:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tag(at:scheme:tokenrange:sentencerange:)
kind: method
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# tag(at:scheme:tokenRange:sentenceRange:)

*Instance Method*

Returns a tag for a single scheme at the specified character position.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
func tag(at charIndex: Int, scheme: NSLinguisticTagScheme, tokenRange: NSRangePointer?, sentenceRange: NSRangePointer?) -> NSLinguisticTag?
```

## Parameters

- `charIndex`: The position of the initial character.
- `scheme`: The tag scheme. See [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) for the possible values.
- `tokenRange`: A pointer to the token range.
- `sentenceRange`: A pointer to the range of the sentence.

## Return Value

Returns the tag for the requested tag scheme, or `nil`. If a tag is returned, this function returns by reference the range of the token to `tokenRange`, and the range of the enclosing sentence to `sentenceRange`, if applicable.

## Discussion

This is a convenience method for calling [`tag(at:unit:scheme:tokenRange:)`](tag(at_unit_scheme_tokenrange_)~f86318.md) and passing [`NSLinguisticTaggerUnit.word`](../nslinguistictaggerunit/word.md) as the linguistic unit.

## See Also

### Getting Linguistic Tags

- [`tag(at:unit:scheme:tokenRange:)`](tag(at_unit_scheme_tokenrange_)~f86318.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position. *(deprecated)*
- [`tag(for:at:unit:scheme:orthography:tokenRange:)`](tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position in a string. *(deprecated)*
- [`tags(in:unit:scheme:options:tokenRanges:)`](tags(in_unit_scheme_options_tokenranges_)~811534.md) — Returns an array of linguistic tags and token ranges for a given string range and linguistic unit. *(deprecated)*
- [`tags(in:scheme:options:tokenRanges:)`](tags(in_scheme_options_tokenranges_)~4834e1.md) — Returns an array of linguistic tags and token ranges for a given string range. *(deprecated)*
- [`tags(for:range:unit:scheme:options:orthography:tokenRanges:)`](tags(for_range_unit_scheme_options_orthography_tokenranges_)~17b324.md) — Returns an array of linguistic tags and token ranges for a given string and linguistic unit. *(deprecated)*
