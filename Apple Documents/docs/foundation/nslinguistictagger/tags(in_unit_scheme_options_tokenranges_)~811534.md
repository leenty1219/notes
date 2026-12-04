---
title: "tags(in:unit:scheme:options:tokenRanges:)"
path: /documentation/foundation/nslinguistictagger/tags(in:unit:scheme:options:tokenranges:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/tags(in:unit:scheme:options:tokenranges:)
kind: method
module: Foundation
platforms: "iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)"
---

# tags(in:unit:scheme:options:tokenRanges:)

*Instance Method*

Returns an array of linguistic tags and token ranges for a given string range and linguistic unit.

**Availability:** iOS 11.0+ (deprecated 27.2), iPadOS 11.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.13+ (deprecated 27.2), tvOS 11.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 4.0+ (deprecated 27.2)

```swift
func tags(in range: NSRange, unit: NSLinguisticTaggerUnit, scheme: NSLinguisticTagScheme, options: NSLinguisticTagger.Options = [], tokenRanges: AutoreleasingUnsafeMutablePointer<NSArray?>?) -> [NSLinguisticTag]
```

## Parameters

- `range`: The range from which to return tags.
- `unit`: The linguistic unit. See [`NSLinguisticTaggerUnit`](../nslinguistictaggerunit.md) for possible values.
- `scheme`: The tag scheme. See [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) for possible values.
- `options`: The linguistic tagger options to use. See [`NSLinguisticTagger.Options`](options.md) for possible values.
- `tokenRanges`: Returns by reference an array of token ranges.

## Return Value

An array of the tags in the requested range.

## Discussion

When the returned array contains an entry that doesn’t have a corresponding tag scheme, that entry is an empty string (`""`).

## See Also

### Getting Linguistic Tags

- [`tag(at:unit:scheme:tokenRange:)`](tag(at_unit_scheme_tokenrange_)~f86318.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position. *(deprecated)*
- [`tag(at:scheme:tokenRange:sentenceRange:)`](tag(at_scheme_tokenrange_sentencerange_)~ba0896.md) — Returns a tag for a single scheme at the specified character position. *(deprecated)*
- [`tag(for:at:unit:scheme:orthography:tokenRange:)`](tag(for_at_unit_scheme_orthography_tokenrange_)~774b49.md) — Returns a tag for a single scheme, for a given linguistic unit, at the specified character position in a string. *(deprecated)*
- [`tags(in:scheme:options:tokenRanges:)`](tags(in_scheme_options_tokenranges_)~4834e1.md) — Returns an array of linguistic tags and token ranges for a given string range. *(deprecated)*
- [`tags(for:range:unit:scheme:options:orthography:tokenRanges:)`](tags(for_range_unit_scheme_options_orthography_tokenranges_)~17b324.md) — Returns an array of linguistic tags and token ranges for a given string and linguistic unit. *(deprecated)*
