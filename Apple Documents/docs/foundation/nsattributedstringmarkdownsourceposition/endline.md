---
title: "endLine"
path: /documentation/foundation/nsattributedstringmarkdownsourceposition/endline
url: https://developer.apple.com/documentation/foundation/nsattributedstringmarkdownsourceposition/endline
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# endLine

*Instance Property*

The line where the text ends in the Markdown source.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
@property (readonly) NSInteger endLine;
```

## Discussion

This property uses `1`-based counting.

## See Also

### Getting Markdown Source Position Properties

- [`startLine`](startline.md) — The line where the text begins in the Markdown source.
- [`startColumn`](startcolumn.md) — The column where the text begins in the Markdown source.
- [`endColumn`](endcolumn.md) — The column where the text ends in the Markdown source.
