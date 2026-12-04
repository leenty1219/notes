---
title: "subtitle"
path: /documentation/mapkit/mklocalsearchcompletion/subtitle
url: https://developer.apple.com/documentation/mapkit/mklocalsearchcompletion/subtitle
kind: property
module: MapKit
platforms: "iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+"
---

# subtitle

*Instance Property*

The subtitle (if any) associated with the point of interest.

**Availability:** iOS 9.3+, iPadOS 9.3+, Mac Catalyst 13.1+, macOS 10.11.4+, tvOS 9.2+, visionOS 1.0+, watchOS 3.0+

```swift
var subtitle: String { get }
```

## Discussion

The string in this property may be empty.

## See Also

### Getting the search completions

- [`title`](title.md) — The title string associated with the point of interest.
- [`titleHighlightRanges`](titlehighlightranges.md) — The ranges of characters to highlight in the title string.
- [`subtitleHighlightRanges`](subtitlehighlightranges.md) — The ranges of characters to highlight in the subtitle string.
