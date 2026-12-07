---
title: "isWord(inUserDictionaries:caseSensitive:)"
path: /documentation/foundation/nsspellserver/isword(inuserdictionaries:casesensitive:)
url: https://developer.apple.com/documentation/foundation/nsspellserver/isword(inuserdictionaries:casesensitive:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# isWord(inUserDictionaries:caseSensitive:)

*Instance Method*

Indicates whether a given word is in the user’s list of learned words or the document’s list of words to ignore.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func isWord(inUserDictionaries word: String, caseSensitive flag: Bool) -> Bool
```

## Parameters

- `word`: The word to compare with those in the user dictionaries.
- `flag`: Specifies whether the comparison is case sensitive.

## Return Value

A Boolean value indicating whether the word is in the user dictionaries. If [`true`](../../swift/true.md), the word is acceptable to the user.
