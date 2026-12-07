---
title: "spellServer(_:checkGrammarIn:language:details:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:checkgrammarin:language:details:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:checkgrammarin:language:details:)
kind: method
module: Foundation
platforms: "macOS 10.5+"
---

# spellServer(_:checkGrammarIn:language:details:)

*Instance Method*

Gives the delegate the opportunity to customize the grammatical analysis of a given string.

**Availability:** macOS 10.5+

```swift
optional func spellServer(_ sender: NSSpellServer, checkGrammarIn stringToCheck: String, language: String?, details: AutoreleasingUnsafeMutablePointer<NSArray?>?) -> NSRange
```

## Parameters

- `sender`: Spell server satisfying a grammatical analysis request.
- `stringToCheck`: String to analyze.
- `language`: Language use in `string`. When `nil`, the language selected in the Spelling panel is used.
- `details`: On output, dictionaries describing grammar-analysis details within the flagged grammatical unit. See the [`NSSpellServer`](../nsspellserver.md) class for information about these dictionaries.

## Return Value

Location of the first flagged grammatical unit within `string`.

## See Also

### Check Grammar and Spelling in Strings

- [`spellServer(_:check:offset:types:options:orthography:wordCount:)`](spellserver(__check_offset_types_options_orthography_wordcount_)~413bf0.md) — Gives the delegate the opportunity to analyze both the spelling and grammar simultaneously, which is more efficient.
- [`spellServer(_:suggestGuessesForWord:inLanguage:)`](spellserver(__suggestguessesforword_inlanguage_)~652866.md) — Gives the delegate the opportunity to suggest guesses to the sender for the correct spelling of the given misspelled word in the specified language.
- [`spellServer(_:findMisspelledWordIn:language:wordCount:countOnly:)`](spellserver(__findmisspelledwordin_language_wordcount_countonly_)~1a31b3.md) — Asks the delegate to search for a misspelled word in a given string, using the specified language, and marking the first misspelled word found by returning its range within the string.
