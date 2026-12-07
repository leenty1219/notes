---
title: "hasProtectedContent"
path: /documentation/avfoundation/avasset/hasprotectedcontent
url: https://developer.apple.com/documentation/avfoundation/avasset/hasprotectedcontent
kind: property
module: AVFoundation
platforms: "iOS 4.2+ (deprecated 16.0), iPadOS 4.2+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# hasProtectedContent

*Instance Property*

A Boolean value that indicates whether the asset contains protected content.

**Availability:** iOS 4.2+ (deprecated 16.0), iPadOS 4.2+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var hasProtectedContent: Bool { get }
```

## Discussion

Assets that contain protected content may not be playable without successful authorization, even if the value of its [`isPlayable`](isplayable.md) property is [`true`](../../swift/true.md).
