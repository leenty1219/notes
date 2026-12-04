---
title: "delegate"
path: /documentation/avkit/avpictureinpicturecontroller/delegate
url: https://developer.apple.com/documentation/avkit/avpictureinpicturecontroller/delegate
kind: property
module: AVKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# delegate

*Instance Property*

A delegate object for a Picture in Picture controller.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
weak var delegate: (any AVPictureInPictureControllerDelegate)? { get set }
```

## See Also

### Accessing the delegate object

- [`AVPictureInPictureControllerDelegate`](../avpictureinpicturecontrollerdelegate.md) — A protocol to adopt to respond to Picture in Picture events.
