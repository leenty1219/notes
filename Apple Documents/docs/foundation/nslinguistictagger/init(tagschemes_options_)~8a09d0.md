---
title: "init(tagSchemes:options:)"
path: /documentation/foundation/nslinguistictagger/init(tagschemes:options:)
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/init(tagschemes:options:)
kind: init
module: Foundation
platforms: "iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)"
---

# init(tagSchemes:options:)

*Initializer*

Creates a linguistic tagger instance using the specified tag schemes and options.

**Availability:** iOS 5.0+ (deprecated 27.2), iPadOS 5.0+ (deprecated 27.2), Mac Catalyst 13.1+ (deprecated 27.2), macOS 10.7+ (deprecated 27.2), tvOS 9.0+ (deprecated 27.2), visionOS 1.0+ (deprecated 27.2), watchOS 2.0+ (deprecated 27.2)

```swift
init(tagSchemes: [NSLinguisticTagScheme], options opts: Int)
```

## Parameters

- `tagSchemes`: An array of tag schemes to be used. See [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) for the possible values.
- `opts`: Reserved for future use. Specify `0` for this parameter.

## Return Value

An initialized linguistic tagger.

## Discussion

Pass any tag schemes to `tagSchemes` that you intend to use with the methods described in Enumerating Linguistic Tags and Getting Linguistic Tags.

> **Tip**
>
>  Avoid specifying tag schemes that you won’t use to ensure optimal performance.

## See Also

### Related Documentation

- [`NSLinguisticTagScheme`](../nslinguistictagscheme.md) — Constants for the tag schemes specified when initializing a linguistic tagger.

### First Steps

- [Tokenizing Natural Language Text](../tokenizing-natural-language-text.md) — Enumerate the words in a string.
- [`string`](string.md) — The string being analyzed by the linguistic tagger. *(deprecated)*
