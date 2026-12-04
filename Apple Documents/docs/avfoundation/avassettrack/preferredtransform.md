---
title: "preferredTransform"
path: /documentation/avfoundation/avassettrack/preferredtransform
url: https://developer.apple.com/documentation/avfoundation/avassettrack/preferredtransform
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)"
---

# preferredTransform

*Instance Property*

The track’s transform preference to apply to its visual content during presentation or processing.

**Availability:** iOS 4.0+ (deprecated 16.0), iPadOS 4.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 9.0)

```swift
var preferredTransform: CGAffineTransform { get }
```

## Discussion

The value of this property is typically, but not always, [`CGAffineTransformIdentity`](../../coregraphics/cgaffinetransformidentity.md).
