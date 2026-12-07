---
title: "tags(for:range:unit:scheme:options:orthography:tokenRanges:)"
path: /documentation/foundation/nslinguistictagger/tags(for:range:unit:scheme:options:orthography:tokenranges:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tags(for:range:unit:scheme:options:orthography:tokenranges:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# tags(for:range:unit:scheme:options:orthography:tokenRanges:)

*Type Method*

Returns an array of linguistic tags and token ranges for a given string and linguistic unit.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
class func tags(for string: String, range: NSRange, unit: NSLinguisticTaggerUnit, scheme: NSLinguisticTagScheme, options: NSLinguisticTagger.Options = [], orthography: NSOrthography?, tokenRanges: AutoreleasingUnsafeMutablePointer<NSArray?>?) -> [NSLinguisticTag]
```

## Parameters

- `string`: The range from which to return tags.
- `range`: The linguistic unit. See [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md) for possible values.
- `unit`: The tag scheme. See [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) for possible values.
- `scheme`: The linguistic tagger options to use. See [`NSLinguisticTagger.Options`](options.md) for possible values.
- `options`: Returns by reference an array of token ranges.

## Return Value

An array of the tags in the requested range.

## Discussion

When the returned array contains an entry that doesn’t have a corresponding tag scheme, that entry is an empty string (`""`).

This is a convenience method for initializing a linguistic tagger, setting the [`string`](string.md) property, and calling the [`tags(in:unit:scheme:options:tokenRanges:)`](tags(in_unit_scheme_options_tokenranges_)~811534.md) method. If you analyze the same string more than once, you should create a linguistic tagger object instead of calling this method.

## See Also

### Getting Linguistic Tags

- [`tag(at:unit:scheme:tokenRange:)`](tag(at_unit_scheme_tokenrange_)~f86318.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position. *(deprecated)*
- [`tag(at:scheme:tokenRange:sentenceRange:)`](tag(at_scheme_tokenrange_sentencerange_)~ba0896.md) — Returns a tag for a single scheme at the specified character position. *(deprecated)*
- [`tag(for:at:unit:scheme:orthography:tokenRange:)`](tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position in a string. *(deprecated)*
- [`tags(in:unit:scheme:options:tokenRanges:)`](tags(in_unit_scheme_options_tokenranges_)~811534.md) — Returns an array of linguistic tags and token ranges for a given string range and linguistic unit. *(deprecated)*
- [`tags(in:scheme:options:tokenRanges:)`](tags(in_scheme_options_tokenranges_)~4834e1.md) — Returns an array of linguistic tags and token ranges for a given string range. *(deprecated)*
