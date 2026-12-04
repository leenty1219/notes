---
title: "omitPunctuation"
path: /documentation/foundation/nslinguistictagger/options/omitpunctuation
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/options/omitpunctuation
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# omitPunctuation

*Type Property*

Omit tokens of type [`punctuation`](../../nslinguistictag/punctuation.md) (all punctuation).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var omitPunctuation: NSLinguisticTagger.Options { get }
```

## See Also

### Constants

- [`omitWords`](omitwords.md) — Omit tokens of type [`word`](../../nslinguistictag/word.md) (items considered to be words).
- [`omitWhitespace`](omitwhitespace.md) — Omit tokens of type [`whitespace`](../../nslinguistictag/whitespace.md) (whitespace of all sorts).
- [`omitOther`](omitother.md) — Omit tokens of type [`other`](../../nslinguistictag/other.md) (non-linguistic items, such as symbols).
- [`joinNames`](joinnames.md) — Typically, multiple-word names will be returned as multiple tokens, following the standard tokenization practice of the tagger.  If this option is set, then multiple-word names will be joined together and returned as a single token.
