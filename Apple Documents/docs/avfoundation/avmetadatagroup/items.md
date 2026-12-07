---
title: "items"
path: /documentation/avfoundation/avmetadatagroup/items
url: https://developer.apple.com/documentation/avfoundation/avmetadatagroup/items
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# items

*Instance Property*

The array of metadata items associated with the metadata group.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var items: [AVMetadataItem] { get }
```

## Discussion

The `items` array may be empty if no metadata items are associated with this group.

## See Also

### Inspecting the metadata group

- [`uniqueID`](uniqueid.md) — The unique identifier for the metadata group.
- [`classifyingLabel`](classifyinglabel.md) — The classifying label associated with the metadata group.
