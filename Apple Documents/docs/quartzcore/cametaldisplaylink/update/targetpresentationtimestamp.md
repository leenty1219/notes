---
title: "targetPresentationTimestamp"
path: /documentation/quartzcore/cametaldisplaylink/update/targetpresentationtimestamp
url: https://developer.apple.com/documentation/quartzcore/cametaldisplaylink/update/targetpresentationtimestamp
kind: property
module: Core Animation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# targetPresentationTimestamp

*Instance Property*

The time the system estimates until the display of the next frame.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var targetPresentationTimestamp: CFTimeInterval { get }
```

## Discussion

Update your animations based on the time difference between this timestamp and the previous timestamp.
