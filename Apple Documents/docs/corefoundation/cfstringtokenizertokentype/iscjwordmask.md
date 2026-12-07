---
title: "isCJWordMask"
path: /documentation/corefoundation/cfstringtokenizertokentype/iscjwordmask
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizertokentype/iscjwordmask
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# isCJWordMask

*Type Property*

Contains kana and/or ideographs.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
static var isCJWordMask: CFStringTokenizerTokenType { get }
```

## See Also

### Constants

- [`normal`](normal.md) — Has a normal token.
- [`hasSubTokensMask`](hassubtokensmask.md) — Compound token which may contain subtokens but with no derived subtokens.
- [`hasDerivedSubTokensMask`](hasderivedsubtokensmask.md) — Compound token which may contain derived subtokens.
- [`hasHasNumbersMask`](hashasnumbersmask.md) — Appears to contain a number.
- [`hasNonLettersMask`](hasnonlettersmask.md) — Contains punctuation, symbols, and so on.
