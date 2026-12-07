---
title: "Snapshot"
path: /documentation/swiftui/documentreader/snapshot
url: https://developer.apple.com/documentation/swiftui/documentreader/snapshot
kind: associatedtype
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# Snapshot

*Associated Type*

The type representing the document’s content after reading.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
associatedtype Snapshot
```

## Discussion

This can be any type: a `String`, a custom struct, or even the document type itself. SwiftUI delivers it to [`apply(snapshot:previous:)`](../readabledocument/apply(snapshot_previous_)~ffdb6c.md) on the main actor after reading completes.

## See Also

### Reading a document

- [`read(from:progress:)`](read(from_progress_)~cc355d.md) — Reads the document’s content from disk.
- [`Source`](source.md) — The type of the source location to read from.
