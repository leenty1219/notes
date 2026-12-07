---
title: "spellServer(_:suggestGuessesForWord:inLanguage:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:suggestguessesforword:inlanguage:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:suggestguessesforword:inlanguage:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# spellServer(_:suggestGuessesForWord:inLanguage:)

*Instance Method*

Gives the delegate the opportunity to suggest guesses to the sender for the correct spelling of the given misspelled word in the specified language.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
optional func spellServer(_ sender: NSSpellServer, suggestGuessesForWord word: String, inLanguage language: String) -> [String]?
```

## Parameters

- `sender`: The `NSSpellServer` object that sent this message.
- `word`: The misspelled word.
- `language`: The language to use for the guesses.

## Return Value

An array of `NSString` objects indicating possible correct spellings.

## See Also

### Check Grammar and Spelling in Strings

- [`spellServer(_:check:offset:types:options:orthography:wordCount:)`](spellserver(__check_offset_types_options_orthography_wordcount_)~413bf0.md) — Gives the delegate the opportunity to analyze both the spelling and grammar simultaneously, which is more efficient.
- [`spellServer(_:checkGrammarIn:language:details:)`](spellserver(__checkgrammarin_language_details_)~d18afa.md) — Gives the delegate the opportunity to customize the grammatical analysis of a given string.
- [`spellServer(_:findMisspelledWordIn:language:wordCount:countOnly:)`](spellserver(__findmisspelledwordin_language_wordcount_countonly_)~1a31b3.md) — Asks the delegate to search for a misspelled word in a given string, using the specified language, and marking the first misspelled word found by returning its range within the string.
