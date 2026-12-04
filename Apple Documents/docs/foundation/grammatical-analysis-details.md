---
title: "Grammatical-Analysis Details"
path: /documentation/foundation/grammatical-analysis-details
url: https://developer.apple.com/documentation/foundation/grammatical-analysis-details
kind: collectionGroup
module: Foundation
---

# Grammatical-Analysis Details

*API Collection*

These constants are used as the keys in the outDetails dictionaries returned by [`NSSpellServer`](nsspellserver.md) and [`checkGrammar(of:startingAt:language:wrap:inSpellDocumentWithTag:details:)`](../appkit/nsspellchecker/checkgrammar(of_startingat_language_wrap_inspelldocumentwithtag_details_)~2a050b.md) ([`NSSpellChecker`](../appkit/nsspellchecker.md)).

## Topics

### Constants

- [`NSGrammarRange`](nsgrammarrange.md) — The value for the `NSGrammarRange` dictionary key should be an `NSValue` containing an `NSRange`, a subrange of the sentence range used as the return value, whose location should be an offset from the beginning of the sentence–so, for ex...
- [`NSGrammarUserDescription`](nsgrammaruserdescription.md) — The value for the `NSGrammarUserDescription` dictionary key should be an `NSString` containing descriptive text about that range, to be presented directly to the user; it is intended that the user description should provide enough inform...
- [`NSGrammarCorrections`](nsgrammarcorrections.md) — The value for the `NSGrammarCorrections` key should be an `NSArray` of `NSStrings` representing potential substitutions to correct the problem, but it is expected that this may not be available in all cases. `NSGrammarUserDescription` or...
