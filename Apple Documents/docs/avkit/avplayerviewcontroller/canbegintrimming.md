---
title: "canBeginTrimming"
path: /documentation/avkit/avplayerviewcontroller/canbegintrimming
url: https://developer.apple.com/documentation/avkit/avplayerviewcontroller/canbegintrimming
kind: property
module: AVKit
platforms: "visionOS 1.0+"
---

# canBeginTrimming

*Instance Property*

A Boolean value that indicates whether the current media supports trimming.

**Availability:** visionOS 1.0+

```swift
var canBeginTrimming: Bool { get }
```

## Mentioned in

- [Trimming and exporting media in visionOS](../trimming-and-exporting-media-in-visionos.md)

## Discussion

Not all media supports trimming. For example, this property returns `false` for HTTP Live Streaming media or protected content.

Observe this property to determine when to change the enabled state of your app UI that initiates trimming.

## See Also

### Presenting the visionOS trimming UI

- [`beginTrimming(completionHandler:)`](begintrimming(completionhandler_)~f29b33.md) — Presents the system trimming interface controls inside the player view.
