---
title: "CFStringTokenizerGetCurrentTokenRange(_:)"
path: /documentation/corefoundation/cfstringtokenizergetcurrenttokenrange(_:)
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizergetcurrenttokenrange(_:)
kind: func
module: Core Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CFStringTokenizerGetCurrentTokenRange(_:)

*Function*

Returns the range of the current token.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func CFStringTokenizerGetCurrentTokenRange(_ tokenizer: CFStringTokenizer!) -> CFRange
```

## Parameters

- `tokenizer`: A CFStringTokenizer object.

## Return Value

The range of the current token, or `{``kCFNotFound`, `0}` if there is no current token.

## See Also

### Getting Information About the Current Token

- [`CFStringTokenizerCopyCurrentTokenAttribute(_:_:)`](cfstringtokenizercopycurrenttokenattribute(____)~d84782.md) — Returns a given attribute of the current token.
- [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](cfstringtokenizergetcurrentsubtokens(________)~5ec406.md) — Retrieves the subtokens or derived subtokens contained in the compound token.
