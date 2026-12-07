---
title: "hasProtectedContent"
path: /documentation/avfoundation/avcomposition/hasprotectedcontent
url: https://developer.apple.com/documentation/avfoundation/avcomposition/hasprotectedcontent
kind: property
module: AVFoundation
platforms: "iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# hasProtectedContent

*Instance Property*

A Boolean value that indicates whether the asset contains protected content.

**Availability:** iOS 4.2+, iPadOS 4.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var hasProtectedContent: Bool { get }
```

## Discussion

Assets that contain protected content may not be playable without successful authorization, even if the value of its [`isPlayable`](../avasset/isplayable.md) property is [`true`](../../swift/true.md).
