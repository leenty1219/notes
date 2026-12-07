---
title: "omitOther"
path: /documentation/foundation/nslinguistictagger/options/omitother
url: https://developer.apple.com/documentation/foundation/nslinguistictagger/options/omitother
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# omitOther

*Type Property*

Omit tokens of type [`other`](../../nslinguistictag/other.md) (non-linguistic items, such as symbols).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var omitOther: NSLinguisticTagger.Options { get }
```

## See Also

### Constants

- [`omitWords`](omitwords.md) — Omit tokens of type [`word`](../../nslinguistictag/word.md) (items considered to be words).
- [`omitPunctuation`](omitpunctuation.md) — Omit tokens of type [`punctuation`](../../nslinguistictag/punctuation.md) (all punctuation).
- [`omitWhitespace`](omitwhitespace.md) — Omit tokens of type [`whitespace`](../../nslinguistictag/whitespace.md) (whitespace of all sorts).
- [`joinNames`](joinnames.md) — Typically, multiple-word names will be returned as multiple tokens, following the standard tokenization practice of the tagger.  If this option is set, then multiple-word names will be joined together and returned as a single token.
