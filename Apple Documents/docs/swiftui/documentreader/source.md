---
title: "Source"
path: /documentation/swiftui/documentreader/source
url: https://developer.apple.com/documentation/swiftui/documentreader/source
kind: associatedtype
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# Source

*Associated Type*

The type of the source location to read from.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
associatedtype Source = URL
```

## Discussion

SwiftUI provides the document’s file URL as the source.

## See Also

### Reading a document

- [`read(from:progress:)`](read(from_progress_)~cc355d.md) — Reads the document’s content from disk.
- [`Snapshot`](snapshot.md) — The type representing the document’s content after reading.
