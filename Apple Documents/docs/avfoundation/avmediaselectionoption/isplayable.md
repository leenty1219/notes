---
title: "isPlayable"
path: /documentation/avfoundation/avmediaselectionoption/isplayable
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption/isplayable
kind: property
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# isPlayable

*Instance Property*

A Boolean value that indicates whether the media selection option is playable.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var isPlayable: Bool { get }
```

## Discussion

If the media data associated with the option cannot be decoded or otherwise rendered, the value of this property is [`false`](../../swift/false.md).
