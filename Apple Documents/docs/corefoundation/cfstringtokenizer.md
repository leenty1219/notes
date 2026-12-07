---
title: "CFStringTokenizer"
path: /documentation/corefoundation/cfstringtokenizer
url: https://developer.apple.com/documentation/corefoundation/cfstringtokenizer
kind: class
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFStringTokenizer

*Class*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CFStringTokenizer
```

## Overview

CFStringTokenizer allows you to tokenize strings into words, sentences or paragraphs in a language-neutral way. It supports languages such as Japanese and Chinese that do not delimit words by spaces, as well as de-compounding German compounds. You can obtain Latin transcription for tokens. It also provides language identification API.

You can use a CFStringTokenizer to break a string into tokens (sub-strings) on the basis of words, sentences, or paragraphs. When you create a tokenizer, you can supply options to further modify the tokenization—see [Tokenization Modifiers](1588024-tokenization-modifiers.md).

In addition, with CFStringTokenizer:

- You can de-compound German compounds
- You can identify the language used in a string (using [`CFStringTokenizerCopyBestStringLanguage(_:_:)`](cfstringtokenizercopybeststringlanguage(____)~87de64.md))
- You can obtain Latin transcription for tokens

To find a token that includes the character specified by character index and set it as the current token, you call [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md). To advance to the next token and set it as the current token, you call [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md). To get the range of current token, you call [`CFStringTokenizerGetCurrentTokenRange(_:)`](cfstringtokenizergetcurrenttokenrange(__)~ca64ef.md). You can use         [`CFStringTokenizerCopyCurrentTokenAttribute(_:_:)`](cfstringtokenizercopycurrenttokenattribute(____)~d84782.md) to get the attribute of the current token. If the current token is a compound, you can call [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](cfstringtokenizergetcurrentsubtokens(________)~5ec406.md) to retrieve the subtokens or derived subtokens contained in the compound token. To guess the language of a string, you call [`CFStringTokenizerCopyBestStringLanguage(_:_:)`](cfstringtokenizercopybeststringlanguage(____)~87de64.md).

## Topics

### Creating a Tokenizer

- [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) — Returns a tokenizer for a given string.

### Setting the String

- [`CFStringTokenizerSetString(_:_:_:)`](cfstringtokenizersetstring(______)~445c58.md) — Sets the string for a tokenizer.

### Changing the Location

- [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md) — Advances the tokenizer to the next token and sets that as the current token.
- [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) — Finds a token that includes the character at a given index, and set it as the current token.

### Getting Information About the Current Token

- [`CFStringTokenizerCopyCurrentTokenAttribute(_:_:)`](cfstringtokenizercopycurrenttokenattribute(____)~d84782.md) — Returns a given attribute of the current token.
- [`CFStringTokenizerGetCurrentTokenRange(_:)`](cfstringtokenizergetcurrenttokenrange(__)~ca64ef.md) — Returns the range of the current token.
- [`CFStringTokenizerGetCurrentSubTokens(_:_:_:_:)`](cfstringtokenizergetcurrentsubtokens(________)~5ec406.md) — Retrieves the subtokens or derived subtokens contained in the compound token.

### Identifying a Language

- [`CFStringTokenizerCopyBestStringLanguage(_:_:)`](cfstringtokenizercopybeststringlanguage(____)~87de64.md) — Guesses a language of a given string and returns the guess as a BCP 47 string.

### Getting the CFStringTokenizer Type ID

- [`CFStringTokenizerGetTypeID()`](cfstringtokenizergettypeid().md) — Returns the type ID for CFStringTokenizer.

### Constants

- [Tokenization Modifiers](1588024-tokenization-modifiers.md) — Tokenization options are used with [`CFStringTokenizerCreate(_:_:_:_:_:)`](cfstringtokenizercreate(__________)~72502e.md) to specify how the string should be tokenized
- [`CFStringTokenizerTokenType`](cfstringtokenizertokentype.md) — Token types returned by [`CFStringTokenizerGoToTokenAtIndex(_:_:)`](cfstringtokenizergototokenatindex(____)~e98fb2.md) and [`CFStringTokenizerAdvanceToNextToken(_:)`](cfstringtokenizeradvancetonexttoken(__)~18073c.md).

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [String Programming Guide for Core Foundation](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFStrings/introCFStrings.html#//apple_ref/doc/uid/10000131i)

### Opaque Types

- [`CFAllocator`](cfallocator.md)
- [`CFArray`](cfarray.md)
- [`CFAttributedString`](cfattributedstring.md)
- [`CFBag`](cfbag.md)
- [`CFBinaryHeap`](cfbinaryheap.md)
- [`CFBitVector`](cfbitvector.md)
- [`CFBoolean`](cfboolean.md)
- [`CFBundle`](cfbundle.md)
- [`CFCalendar`](cfcalendar.md)
- [`CFCharacterSet`](cfcharacterset.md)
- [`CFData`](cfdata.md)
- [`CFDate`](cfdate.md)
- [`CFDateFormatter`](cfdateformatter.md)
- [`CFDictionary`](cfdictionary.md)
- [`CFError`](cferror.md)
