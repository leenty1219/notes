---
title: "CFStringTokenizerTokenType"
path: /documentation/corefoundation/cfstringtokenizertokentype
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizertokentype
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringTokenizerTokenType

*Structure*

Token types returned by [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) and [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md).

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFStringTokenizerTokenType
```

## Overview

See [http://www.unicode.org/reports/tr29/#Word_Boundaries](http://www.unicode.org/reports/tr29/#Word_Boundaries) for a detailed description of word boundaries.

## Topics

### Constants

- [`normal`](cfstringtokenizertokentype/normal.md) — Has a normal token.
- [`hasSubTokensMask`](cfstringtokenizertokentype/hassubtokensmask.md) — Compound token which may contain subtokens but with no derived subtokens.
- [`hasDerivedSubTokensMask`](cfstringtokenizertokentype/hasderivedsubtokensmask.md) — Compound token which may contain derived subtokens.
- [`hasHasNumbersMask`](cfstringtokenizertokentype/hashasnumbersmask.md) — Appears to contain a number.
- [`hasNonLettersMask`](cfstringtokenizertokentype/hasnonlettersmask.md) — Contains punctuation, symbols, and so on.
- [`isCJWordMask`](cfstringtokenizertokentype/iscjwordmask.md) — Contains kana and/or ideographs.

### Initializers

- [`init(rawValue:)`](cfstringtokenizertokentype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Constants

- [Tokenization Modifiers](1588024-tokenization-modifiers.md) — Tokenization options are used with [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) to specify how the string should be tokenized
