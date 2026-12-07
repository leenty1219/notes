---
title: "error"
path: /documentation/avfoundation/avassetexportsession/error
url: https://developer.apple.com/documentation/avfoundation/avassetexportsession/error
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# error

*Instance Property*

An optional error object.

**Availability:** iOS 4.0+ (deprecated 18.0), iPadOS 4.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.7+ (deprecated 15.0), tvOS 9.0+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
var error: (any Error)? { get }
```

## Discussion

The default value of this property is `nil`. The export session sets it to an error object if its status changes to [`AVAssetExportSession.Status.failed`](status-swift.enum/failed.md) or [`AVAssetExportSession.Status.cancelled`](status-swift.enum/cancelled.md).
