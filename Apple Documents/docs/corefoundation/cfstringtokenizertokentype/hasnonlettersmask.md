---
title: "hasNonLettersMask"
path: /documentation/corefoundation/cfstringtokenizertokentype/hasnonlettersmask
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizertokentype/hasnonlettersmask
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hasNonLettersMask

*Type Property*

Contains punctuation, symbols, and so on.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var hasNonLettersMask: CFStringTokenizerTokenType { get }
```

## Discussion

Given the way Unicode word break works, this means it is a standalone punctuation or symbol character, or a string of such.

## See Also

### Constants

- [`normal`](normal.md) — Has a normal token.
- [`hasSubTokensMask`](hassubtokensmask.md) — Compound token which may contain subtokens but with no derived subtokens.
- [`hasDerivedSubTokensMask`](hasderivedsubtokensmask.md) — Compound token which may contain derived subtokens.
- [`hasHasNumbersMask`](hashasnumbersmask.md) — Appears to contain a number.
- [`isCJWordMask`](iscjwordmask.md) — Contains kana and/or ideographs.
