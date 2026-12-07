---
title: "primaryItem"
path: /documentation/avfoundation/avplayerinterstitialevent/primaryitem
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/primaryitem
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# primaryItem

*Instance Property*

The player item that represents the primary content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
weak var primaryItem: AVPlayerItem? { get }
```

## Discussion

The item must contain an [`AVAsset`](../avasset.md) that provides intrinsic mappings from its timeline to realtime dates.

## See Also

### Accessing player items

- [`templateItems`](templateitems.md) — An array of player item configurations to use as templates for player items that play interstitial content.
