---
title: "withoutAnchoringBounds"
path: /documentation/foundation/nsregularexpression/matchingoptions/withoutanchoringbounds
url: https://developer.apple.com/documentation/foundation/nsregularexpression/matchingoptions/withoutanchoringbounds
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# withoutAnchoringBounds

*Type Property*

Specifies that `^` and `$` will not automatically match the beginning and end of the search range, but will still match the beginning and end of the entire string. This constant has no effect if the search range contains the entire string. See [`enumerateMatches(in:options:range:using:)`](../enumeratematches(in_options_range_using_)~a0ee78.md) for a description of the constant in context.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var withoutAnchoringBounds: NSRegularExpression.MatchingOptions { get }
```

## See Also

### Constants

- [`reportProgress`](reportprogress.md) — Call the Block periodically during long-running match operations. This option has no effect for methods other than [`enumerateMatches(in:options:range:using:)`](../enumeratematches(in_options_range_using_)~a0ee78.md). See [`enumerateMatc...
- [`reportCompletion`](reportcompletion.md) — Call the Block once after the completion of any matching. This option has no effect for methods other than [`enumerateMatches(in:options:range:using:)`](../enumeratematches(in_options_range_using_)~a0ee78.md). See [`enumerateMatches(in:o...
- [`anchored`](anchored.md) — Specifies that matches are limited to those at the start of the search range. See [`enumerateMatches(in:options:range:using:)`](../enumeratematches(in_options_range_using_)~a0ee78.md) for a description of the constant in context.
- [`withTransparentBounds`](withtransparentbounds.md) — Specifies that matching may examine parts of the string beyond the bounds of the search range, for purposes such as word boundary detection, lookahead, etc. This constant has no effect if the search range contains the entire string. See ...
