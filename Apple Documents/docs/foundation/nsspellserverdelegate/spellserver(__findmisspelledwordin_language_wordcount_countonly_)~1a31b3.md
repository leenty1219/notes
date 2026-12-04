---
title: "spellServer(_:findMisspelledWordIn:language:wordCount:countOnly:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:findmisspelledwordin:language:wordcount:countonly:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:findmisspelledwordin:language:wordcount:countonly:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# spellServer(_:findMisspelledWordIn:language:wordCount:countOnly:)

*Instance Method*

Asks the delegate to search for a misspelled word in a given string, using the specified language, and marking the first misspelled word found by returning its range within the string.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
optional func spellServer(_ sender: NSSpellServer, findMisspelledWordIn stringToCheck: String, language: String, wordCount: UnsafeMutablePointer<Int>, countOnly: Bool) -> NSRange
```

## Parameters

- `sender`: The `NSSpellServer` object that sent this message.
- `stringToCheck`: The string to search for the misspelled word.
- `language`: The language to use for the search.
- `wordCount`: On output, returns by reference the number of words from the beginning of the string object until the misspelled word (or the end of string).
- `countOnly`: If [`true`](../../swift/true.md), the method only counts the words in the string object and does not spell checking.

## Return Value

The range of the misspelled word within the given string.

## Discussion

Send [`isWord(inUserDictionaries:caseSensitive:)`](../nsspellserver/isword(inuserdictionaries_casesensitive_)~ff7901.md) to the spelling server to determine if the word exists in the user’s language dictionaries.

## See Also

### Check Grammar and Spelling in Strings

- [`spellServer(_:check:offset:types:options:orthography:wordCount:)`](spellserver(__check_offset_types_options_orthography_wordcount_)~413bf0.md) — Gives the delegate the opportunity to analyze both the spelling and grammar simultaneously, which is more efficient.
- [`spellServer(_:suggestGuessesForWord:inLanguage:)`](spellserver(__suggestguessesforword_inlanguage_)~652866.md) — Gives the delegate the opportunity to suggest guesses to the sender for the correct spelling of the given misspelled word in the specified language.
- [`spellServer(_:checkGrammarIn:language:details:)`](spellserver(__checkgrammarin_language_details_)~d18afa.md) — Gives the delegate the opportunity to customize the grammatical analysis of a given string.
