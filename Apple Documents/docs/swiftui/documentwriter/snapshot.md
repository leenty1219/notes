---
title: "Snapshot"
path: /documentation/swiftui/documentwriter/snapshot
url: https://developer.apple.com/documentation/swiftui/documentwriter/snapshot
kind: associatedtype
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# Snapshot

*Associated Type*

The type representing the document’s content to write.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
associatedtype Snapshot
```

## Discussion

This is the same type returned by [`snapshot(contentType:)`](../writabledocument/snapshot(contenttype_)~e92794.md). It crosses an actor boundary (from main actor to background), so use `sending` annotations or make it `Sendable`.

## See Also

### Writing a document

- [`write(snapshot:to:previous:progress:)`](write(snapshot_to_previous_progress_)~76c6d1.md) — Writes the document content to disk.
- [`Destination`](destination.md) — The type of the destination location to write to.
