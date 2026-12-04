---
title: "isPaused"
path: /documentation/quartzcore/cametaldisplaylink/ispaused
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/ispaused
kind: property
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# isPaused

*Instance Property*

A Boolean value that indicates whether the system suspends the display link’s notifications to the target.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var isPaused: Bool { get set }
```

## Discussion

You can instruct the display link to stop sending notifications to the delegate by setting the property to [`true`](../../swift/true.md). The property defaults to [`false`](../../swift/false.md).
