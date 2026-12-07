---
title: "CFStringTokenizerGoToTokenAtIndex(_:_:)"
path: /documentation/corefoundation/cfstringtokenizergototokenatindex(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizergototokenatindex(_:_:)
kind: func
module: Core Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFStringTokenizerGoToTokenAtIndex(_:_:)

*Function*

Finds a token that includes the character at a given index, and set it as the current token.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFStringTokenizerGoToTokenAtIndex(_ tokenizer: CFStringTokenizer!, _ index: CFIndex) -> CFStringTokenizerTokenType
```

## Parameters

- `tokenizer`: A CFStringTokenizer object.
- `index`: The index of a character in the string for `tokenizer`.

## Return Value

The type of the token if the tokenizer succeeded in finding a token and setting it as the current token. Returns `kCFStringTokenizerTokenNone` if the tokenizer failed to find a token. For possible values, see [`CFStringTokenizerTokenType`](cfstringtokenizertokentype.md).

## Discussion

You can obtain the range and attribute of the token calling [`CFStringTokenizerGetCurrentTokenRange(_:)`](cfstringtokenizergetcurrenttokenrange(__)~ca64ef.md) and [`CFStringTokenizerCopyCurrentTokenAttribute(_:_:)`](cfstringtokenizercopycurrenttokenattribute(____)~d84782.md). If the token is a compound (with type `kCFStringTokenizerTokenHasSubTokensMask` or `kCFStringTokenizerTokenHasDerivedSubTokensMask`), you can obtain its subtokens and (or) derived subtokens by calling [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](cfstringtokenizergetcurrentsubtokens(________)~5ec406.md).

## See Also

### Changing the Location

- [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md) — Advances the tokenizer to the next token and sets that as the current token.
