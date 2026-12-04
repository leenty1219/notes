---
title: "startColumn"
path: /documentation/foundation/nsattributedstringmarkdownsourceposition/startcolumn
url: https://developer.apple.com/documentation/foundation/nsattributedstringmarkdownsourceposition/startcolumn
kind: property
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# startColumn

*Instance Property*

The column where the text begins in the Markdown source.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```occ
@property (readonly) NSInteger startColumn;
```

## Discussion

This property uses `1`-based counting. Columns represent UTF-8 indices; for multi-byte characters, the column indicates the first byte.

## See Also

### Getting Markdown Source Position Properties

- [`startLine`](startline.md) — The line where the text begins in the Markdown source.
- [`endLine`](endline.md) — The line where the text ends in the Markdown source.
- [`endColumn`](endcolumn.md) — The column where the text ends in the Markdown source.
