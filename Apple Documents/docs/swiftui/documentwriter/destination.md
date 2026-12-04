---
title: "Destination"
path: /documentation/swiftui/documentwriter/destination
url: https://developer.apple.com/documentation/swiftui/documentwriter/destination
kind: associatedtype
module: SwiftUI
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# Destination

*Associated Type*

The type of the destination location to write to.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
associatedtype Destination = URL
```

## Discussion

SwiftUI provides the document’s file URL as the destination.

## See Also

### Writing a document

- [`write(snapshot:to:previous:progress:)`](write(snapshot_to_previous_progress_)~76c6d1.md) — Writes the document content to disk.
- [`Snapshot`](snapshot.md) — The type representing the document’s content to write.
