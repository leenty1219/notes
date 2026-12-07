---
title: "tag(for:at:unit:scheme:orthography:tokenRange:)"
path: /documentation/foundation/nslinguistictagger/tag(for:at:unit:scheme:orthography:tokenrange:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tag(for:at:unit:scheme:orthography:tokenrange:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# tag(for:at:unit:scheme:orthography:tokenRange:)

*Type Method*

Returns a tag for a single scheme, for a given linguistic unit, at the specified character position in a string.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
class func tag(for string: String, at charIndex: Int, unit: NSLinguisticTaggerUnit, scheme: NSLinguisticTagScheme, orthography: NSOrthography?, tokenRange: NSRangePointer?) -> NSLinguisticTag?
```

## Parameters

- `string`: The position of the initial character.
- `charIndex`: The linguistic unit. See [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md) for possible values.
- `unit`: The tag scheme. See [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) for possible values.
- `scheme`: A pointer to the token range.

## Return Value

Returns the tag for the requested tag scheme and linguistic unit, or `nil`. If a tag is returned, this function returns by reference the range of the token to `tokenRange`.

## Discussion

This is a convenience method for initializing a linguistic tagger, setting the [`string`](string.md) property, and calling the [`tag(for:at:unit:scheme:orthography:tokenRange:)`](tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md) method. If you analyze the same string more than once, you should create a linguistic tagger object instead of calling this method.

## See Also

### Getting Linguistic Tags

- [`tag(at:unit:scheme:tokenRange:)`](tag(at_unit_scheme_tokenrange_)~f86318.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position. *(deprecated)*
- [`tag(at:scheme:tokenRange:sentenceRange:)`](tag(at_scheme_tokenrange_sentencerange_)~ba0896.md) — Returns a tag for a single scheme at the specified character position. *(deprecated)*
- [`tags(in:unit:scheme:options:tokenRanges:)`](tags(in_unit_scheme_options_tokenranges_)~811534.md) — Returns an array of linguistic tags and token ranges for a given string range and linguistic unit. *(deprecated)*
- [`tags(in:scheme:options:tokenRanges:)`](tags(in_scheme_options_tokenranges_)~4834e1.md) — Returns an array of linguistic tags and token ranges for a given string range. *(deprecated)*
- [`tags(for:range:unit:scheme:options:orthography:tokenRanges:)`](tags(for_range_unit_scheme_options_orthography_tokenranges_)~17b324.md) — Returns an array of linguistic tags and token ranges for a given string and linguistic unit. *(deprecated)*
