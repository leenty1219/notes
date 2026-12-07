---
title: "NSSpellServerDelegate"
path: /documentation/foundation/nsspellserverdelegate
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate
kind: protocol
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# NSSpellServerDelegate

*Protocol*

The optional methods implemented by the delegate of a spell server.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
protocol NSSpellServerDelegate : NSObjectProtocol
```

## Topics

### Check Grammar and Spelling in Strings

- [`spellServer(_:check:offset:types:options:orthography:wordCount:)`](nsspellserverdelegate/spellserver(__check_offset_types_options_orthography_wordcount_)~413bf0.md) — Gives the delegate the opportunity to analyze both the spelling and grammar simultaneously, which is more efficient.
- [`spellServer(_:suggestGuessesForWord:inLanguage:)`](nsspellserverdelegate/spellserver(__suggestguessesforword_inlanguage_)~652866.md) — Gives the delegate the opportunity to suggest guesses to the sender for the correct spelling of the given misspelled word in the specified language.
- [`spellServer(_:checkGrammarIn:language:details:)`](nsspellserverdelegate/spellserver(__checkgrammarin_language_details_)~d18afa.md) — Gives the delegate the opportunity to customize the grammatical analysis of a given string.
- [`spellServer(_:findMisspelledWordIn:language:wordCount:countOnly:)`](nsspellserverdelegate/spellserver(__findmisspelledwordin_language_wordcount_countonly_)~1a31b3.md) — Asks the delegate to search for a misspelled word in a given string, using the specified language, and marking the first misspelled word found by returning its range within the string.

### Managing the Spelling Dictionary

- [`spellServer(_:didForgetWord:inLanguage:)`](nsspellserverdelegate/spellserver(__didforgetword_inlanguage_)~f04860.md) — Notifies the delegate that the sender has removed the specified word from the user’s list of acceptable words in the specified language.
- [`spellServer(_:didLearnWord:inLanguage:)`](nsspellserverdelegate/spellserver(__didlearnword_inlanguage_)~1ea33e.md) — Notifies the delegate that the sender has added the specified word to the user’s list of acceptable words in the specified language.
- [`spellServer(_:suggestCompletionsForPartialWordRange:in:language:)`](nsspellserverdelegate/spellserver(__suggestcompletionsforpartialwordrange_in_language_)~ee553e.md) — This delegate method returns an array of possible word completions from the spell checker, based on a partially completed string and a given range.
- [`spellServer(_:recordResponse:toCorrection:forWord:language:)`](nsspellserverdelegate/spellserver(__recordresponse_tocorrection_forword_language_)~55a156.md) — Notifies the spell checker of the users’s response to a correction.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Spelling and Grammar

- [`NSSpellServer`](nsspellserver.md) — A server that your app uses to provide a spell checker service to other apps running in the system.
