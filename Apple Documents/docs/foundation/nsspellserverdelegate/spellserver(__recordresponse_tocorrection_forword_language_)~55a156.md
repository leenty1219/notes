---
title: "spellServer(_:recordResponse:toCorrection:forWord:language:)"
path: /documentation/foundation/nsspellserverdelegate/spellserver(_:recordresponse:tocorrection:forword:language:)
url: https://developer.apple.com/documentation/foundation/nsspellserverdelegate/spellserver(_:recordresponse:tocorrection:forword:language:)
kind: method
module: Foundation
platforms: "macOS 10.7+"
---

# spellServer(_:recordResponse:toCorrection:forWord:language:)

*Instance Method*

Notifies the spell checker of the users’s response to a correction.

**Availability:** macOS 10.7+

```swift
optional func spellServer(_ sender: NSSpellServer, recordResponse response: Int, toCorrection correction: String, forWord word: String, language: String)
```

## Parameters

- `sender`: The spell server.
- `response`: The user’s response.
- `correction`: The corrected word. This should match the original correction.
- `word`: The original word. This should match the original correction.
- `language`: The language being edited. This should match the original correction.

## Discussion

When the user accepts, rejects, or edits an autocorrection, the view notifies the [`NSSpellChecker`](../../appkit/nsspellchecker.md) class of what happened in the client application, and `NSSpellChecker` then invokes this method, so that it can record that and modify future autocorrection behavior based on what it has learned from the user’s actions.

## See Also

### Managing the Spelling Dictionary

- [`spellServer(_:didForgetWord:inLanguage:)`](spellserver(__didforgetword_inlanguage_)~f04860.md) — Notifies the delegate that the sender has removed the specified word from the user’s list of acceptable words in the specified language.
- [`spellServer(_:didLearnWord:inLanguage:)`](spellserver(__didlearnword_inlanguage_)~1ea33e.md) — Notifies the delegate that the sender has added the specified word to the user’s list of acceptable words in the specified language.
- [`spellServer(_:suggestCompletionsForPartialWordRange:in:language:)`](spellserver(__suggestcompletionsforpartialwordrange_in_language_)~ee553e.md) — This delegate method returns an array of possible word completions from the spell checker, based on a partially completed string and a given range.
