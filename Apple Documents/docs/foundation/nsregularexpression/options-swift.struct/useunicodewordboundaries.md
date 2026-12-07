---
title: "useUnicodeWordBoundaries"
path: /documentation/foundation/nsregularexpression/options-swift.struct/useunicodewordboundaries
url: https://developer.apple.com/documentation/foundation/nsregularexpression/options-swift.struct/useunicodewordboundaries
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# useUnicodeWordBoundaries

*Type Property*

Use Unicode `TR#29` to specify word boundaries (otherwise, traditional regular expression word boundaries are used).

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var useUnicodeWordBoundaries: NSRegularExpression.Options { get }
```

## See Also

### Constants

- [`caseInsensitive`](caseinsensitive.md) — Match letters in the pattern independent of case.
- [`allowCommentsAndWhitespace`](allowcommentsandwhitespace.md) — Ignore whitespace and #-prefixed comments in the pattern.
- [`ignoreMetacharacters`](ignoremetacharacters.md) — Treat the entire pattern as a literal string.
- [`dotMatchesLineSeparators`](dotmatcheslineseparators.md) — Allow `.` to match any character, including line separators.
- [`anchorsMatchLines`](anchorsmatchlines.md) — Allow `^` and `$` to match the start and end of lines.
- [`useUnixLineSeparators`](useunixlineseparators.md) — Treat only `\n` as a line separator (otherwise, all standard line separators are used).
