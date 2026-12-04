---
title: "spellServer(_:didForgetWord:inLanguage:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:didforgetword:inlanguage:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:didforgetword:inlanguage:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# spellServer(_:didForgetWord:inLanguage:)

*Instance Method*

Notifies the delegate that the sender has removed the specified word from the user’s list of acceptable words in the specified language.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
optional func spellServer(_ sender: NSSpellServer, didForgetWord word: String, inLanguage language: String)
```

## Parameters

- `sender`: The `NSSpellServer` object that removed the word.
- `word`: The word that was removed.
- `language`: The language of the removed word.

## Discussion

If your delegate maintains a similar auxiliary word list, you may wish to edit the list accordingly.

## See Also

### Managing the Spelling Dictionary

- [`spellServer(_:didLearnWord:inLanguage:)`](spellserver(__didlearnword_inlanguage_)~1ea33e.md) — Notifies the delegate that the sender has added the specified word to the user’s list of acceptable words in the specified language.
- [`spellServer(_:suggestCompletionsForPartialWordRange:in:language:)`](spellserver(__suggestcompletionsforpartialwordrange_in_language_)~ee553e.md) — This delegate method returns an array of possible word completions from the spell checker, based on a partially completed string and a given range.
- [`spellServer(_:recordResponse:toCorrection:forWord:language:)`](spellserver(__recordresponse_tocorrection_forword_language_)~55a156.md) — Notifies the spell checker of the users’s response to a correction.
