---
title: "hasDerivedSubTokensMask"
path: /documentation/corefoundation/cfstringtokenizertokentype/hasderivedsubtokensmask
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizertokentype/hasderivedsubtokensmask
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hasDerivedSubTokensMask

*Type Property*

Compound token which may contain derived subtokens.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var hasDerivedSubTokensMask: CFStringTokenizerTokenType { get }
```

## Discussion

You can obtain subtokens and derived subtokens by calling [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](../cfstringtokenizergetcurrentsubtokens(________)~5ec406.md).

## See Also

### Constants

- [`normal`](normal.md) — Has a normal token.
- [`hasSubTokensMask`](hassubtokensmask.md) — Compound token which may contain subtokens but with no derived subtokens.
- [`hasHasNumbersMask`](hashasnumbersmask.md) — Appears to contain a number.
- [`hasNonLettersMask`](hasnonlettersmask.md) — Contains punctuation, symbols, and so on.
- [`isCJWordMask`](iscjwordmask.md) — Contains kana and/or ideographs.
