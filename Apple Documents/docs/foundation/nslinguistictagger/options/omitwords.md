---
title: "omitWords"
path: /documentation/foundation/nslinguistictagger/options/omitwords
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/options/omitwords
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# omitWords

*Type Property*

Omit tokens of type [`word`](../../nslinguistictag/word.md) (items considered to be words).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var omitWords: NSLinguisticTagger.Options { get }
```

## See Also

### Constants

- [`omitPunctuation`](omitpunctuation.md) — Omit tokens of type [`punctuation`](../../nslinguistictag/punctuation.md) (all punctuation).
- [`omitWhitespace`](omitwhitespace.md) — Omit tokens of type [`whitespace`](../../nslinguistictag/whitespace.md) (whitespace of all sorts).
- [`omitOther`](omitother.md) — Omit tokens of type [`other`](../../nslinguistictag/other.md) (non-linguistic items, such as symbols).
- [`joinNames`](joinnames.md) — Typically, multiple-word names will be returned as multiple tokens, following the standard tokenization practice of the tagger.  If this option is set, then multiple-word names will be joined together and returned as a single token.
