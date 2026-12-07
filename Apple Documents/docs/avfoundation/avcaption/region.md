---
title: "region"
path: /documentation/avfoundation/avcaption/region
url: https://developer.apple.com/documentation/avfoundation/avcaption/region
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS"
---

# region

*Instance Property*

The region in which the caption exists.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS

```swift
var region: AVCaptionRegion? { get }
```

## Discussion

This property is `nil` when the underlying caption format doesn’t support or use regions.
