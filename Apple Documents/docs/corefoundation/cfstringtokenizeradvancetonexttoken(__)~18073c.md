---
title: "CFStringTokenizerAdvanceToNextToken(_:)"
path: /documentation/corefoundation/cfstringtokenizeradvancetonexttoken(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizeradvancetonexttoken(_:)
kind: func
module: Core Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFStringTokenizerAdvanceToNextToken(_:)

*Function*

Advances the tokenizer to the next token and sets that as the current token.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFStringTokenizerAdvanceToNextToken(_ tokenizer: CFStringTokenizer!) -> CFStringTokenizerTokenType
```

## Parameters

- `tokenizer`: A CFStringTokenizer object.

## Return Value

The type of the token if the tokenizer succeeded in finding a token and setting it as current token. Returns `kCFStringTokenizerTokenNone` if the tokenizer failed to find a token. For possible values, see [`CFStringTokenizerTokenType`](cfstringtokenizertokentype.md).

## Discussion

If there is no preceding call to [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) or [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md), the function finds the first token in the range specified by the [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md). If there is a preceding, successful, call to [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) or [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md) and there is a current token, proceeds to the next token. If a token is found, it is set as the current token and the function returns `true`; otherwise the current token is invalidated and the function returns `false`.

You can obtain the range and attribute of the token calling [`CFStringTokenizerGetCurrentTokenRange(_:)`](cfstringtokenizergetcurrenttokenrange(__)~ca64ef.md) and [`CFStringTokenizerCopyCurrentTokenAttribute(_:_:)`](cfstringtokenizercopycurrenttokenattribute(____)~d84782.md). If the token is a compound (with type `kCFStringTokenizerTokenHasSubTokensMask` or `kCFStringTokenizerTokenHasDerivedSubTokensMask`), you can obtain its subtokens and (or) derived subtokens by calling [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](cfstringtokenizergetcurrentsubtokens(________)~5ec406.md).

## See Also

### Changing the Location

- [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) — Finds a token that includes the character at a given index, and set it as the current token.
