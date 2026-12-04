---
title: "playerViewController"
path: /documentation/avkit/avcontentproposalviewcontroller/playerviewcontroller
url: https://developer.apple.com/documentation/avkit/avcontentproposalviewcontroller/playerviewcontroller
kind: property
module: AVKit
platforms: "tvOS 10.0+"
---

# playerViewController

*Instance Property*

The player view controller that presents a content proposal.

**Availability:** tvOS 10.0+

```swift
weak var playerViewController: AVPlayerViewController? { get }
```

## Discussion

The framework sets this property value during the presentation of the content proposal. It may be `nil` at other times.
