---
title: "detectsCustomRoutes"
path: /documentation/avfoundation/avroutedetector/detectscustomroutes
url: https://developer.apple.com/documentation/avfoundation/avroutedetector/detectscustomroutes
kind: property
module: AVFoundation
platforms: "iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# detectsCustomRoutes

*Instance Property*

A Boolean value that indicates whether route detection includes custom routes.

**Availability:** iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var detectsCustomRoutes: Bool { get set }
```

## Discussion

The default value is [`false`](../../swift/false.md). Only set it to [`true`](../../swift/true.md) if your app uses an instance of [`AVCustomRoutingController`](../../avrouting/avcustomroutingcontroller.md).
