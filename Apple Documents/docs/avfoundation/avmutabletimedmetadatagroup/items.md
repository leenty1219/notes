---
title: "items"
path: /documentation/avfoundation/avmutabletimedmetadatagroup/items
url: https://developer.apple.com/documentation/avfoundation/avmutabletimedmetadatagroup/items
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# items

*Instance Property*

An array of metadata items in the timed metadata group.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var items: [AVMetadataItem] { get set }
```

## Discussion

The array contains instances of [`AVMetadataItem`](../avmetadataitem.md).

## See Also

### Configuring the group

- [`timeRange`](timerange.md) — The time range of the timed metadata.
