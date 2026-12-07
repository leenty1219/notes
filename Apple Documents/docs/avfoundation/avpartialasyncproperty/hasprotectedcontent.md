---
title: "hasProtectedContent"
path: /documentation/avfoundation/avpartialasyncproperty/hasprotectedcontent
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/hasprotectedcontent
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# hasProtectedContent

*Type Property*

A Boolean value that indicates whether the asset contains protected content.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static var hasProtectedContent: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

Assets that contain protected content may not be playable without successful authorization, even if the value of its [`isPlayable`](../avasset/isplayable.md) property is [`true`](../../swift/true.md).
