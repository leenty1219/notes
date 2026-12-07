---
title: "kCFStringTokenizerAttributeLanguage"
path: /documentation/corefoundation/kcfstringtokenizerattributelanguage
url: https://developer.apple.com/documentation/corefoundation/kcfstringtokenizerattributelanguage
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFStringTokenizerAttributeLanguage

*Global Variable*

Tells the tokenizer to prepare the language (specified as an RFC 3066bis string) when it tokenizes the string.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCFStringTokenizerAttributeLanguage: CFOptionFlags { get }
```

## Discussion

Used with [`kCFStringTokenizerUnitSentence`](kcfstringtokenizerunitsentence.md) or [`kCFStringTokenizerUnitParagraph`](kcfstringtokenizerunitparagraph.md).

## See Also

### Constants

- [`kCFStringTokenizerUnitWord`](kcfstringtokenizerunitword.md) — Specifies that a string should be tokenized by word. The `locale` parameter of [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) is ignored.
- [`kCFStringTokenizerUnitSentence`](kcfstringtokenizerunitsentence.md) — Specifies that a string should be tokenized by sentence. The `locale` parameter of [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) is ignored.
- [`kCFStringTokenizerUnitParagraph`](kcfstringtokenizerunitparagraph.md) — Specifies that a string should be tokenized by paragraph. The `locale` parameter of [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) is ignored.
- [`kCFStringTokenizerUnitLineBreak`](kcfstringtokenizerunitlinebreak.md) — Specifies that a string should be tokenized by line break. The `locale` parameter of [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) is ignored.
- [`kCFStringTokenizerUnitWordBoundary`](kcfstringtokenizerunitwordboundary.md) — Specifies that a string should be tokenized by locale-sensitive word boundary.
- [`kCFStringTokenizerAttributeLatinTranscription`](kcfstringtokenizerattributelatintranscription.md) — Used with `kCFStringTokenizerUnitWord`, tells the tokenizer to prepare the Latin transcription when it tokenizes the string.
