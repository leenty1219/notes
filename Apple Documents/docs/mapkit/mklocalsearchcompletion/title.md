---
title: "title"
path: /documentation/mapkit/mklocalsearchcompletion/title
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompletion/title
kind: property
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# title

*Instance Property*

The title string associated with the point of interest.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
var title: String { get }
```

## Discussion

The local search completion object ensures this string isn’t empty.

## See Also

### Getting the search completions

- [`subtitle`](subtitle.md) — The subtitle (if any) associated with the point of interest.
- [`titleHighlightRanges`](titlehighlightranges.md) — The ranges of characters to highlight in the title string.
- [`subtitleHighlightRanges`](subtitlehighlightranges.md) — The ranges of characters to highlight in the subtitle string.
