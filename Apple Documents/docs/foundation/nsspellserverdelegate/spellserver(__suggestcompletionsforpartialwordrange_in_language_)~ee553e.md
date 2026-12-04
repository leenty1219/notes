---
title: "spellServer(_:suggestCompletionsForPartialWordRange:in:language:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:suggestcompletionsforpartialwordrange:in:language:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:suggestcompletionsforpartialwordrange:in:language:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# spellServer(_:suggestCompletionsForPartialWordRange:in:language:)

*Instance Method*

This delegate method returns an array of possible word completions from the spell checker, based on a partially completed string and a given range.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
optional func spellServer(_ sender: NSSpellServer, suggestCompletionsForPartialWordRange range: NSRange, in string: String, language: String) -> [String]?
```

## Parameters

- `sender`: The `NSSpellServer` object that sent this message.
- `range`: The range of the partially completed word.
- `string`: The string containing the partial word range.
- `language`: The language to use for the completion.

## Return Value

An array of `NSString` objects indicating possible completions.

## See Also

### Related Documentation

- [`completions(forPartialWordRange:in:language:inSpellDocumentWithTag:)`](../../appkit/nsspellchecker/completions(forpartialwordrange_in_language_inspelldocumentwithtag_)~286ec2.md) — Provides a list of complete words that the user might be trying to type based on a partial word in a given string.

### Managing the Spelling Dictionary

- [`spellServer(_:didForgetWord:inLanguage:)`](spellserver(__didforgetword_inlanguage_)~f04860.md) — Notifies the delegate that the sender has removed the specified word from the user’s list of acceptable words in the specified language.
- [`spellServer(_:didLearnWord:inLanguage:)`](spellserver(__didlearnword_inlanguage_)~1ea33e.md) — Notifies the delegate that the sender has added the specified word to the user’s list of acceptable words in the specified language.
- [`spellServer(_:recordResponse:toCorrection:forWord:language:)`](spellserver(__recordresponse_tocorrection_forword_language_)~55a156.md) — Notifies the spell checker of the users’s response to a correction.
