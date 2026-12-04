---
title: "isPlayable"
path: /documentation/avfoundation/avasset/isplayable
url: https://developer.apple.com/documentation/avfoundation/avasset/isplayable
kind: property
module: AVFoundation
platforms: "iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# isPlayable

*Instance Property*

A Boolean value that indicates whether the asset has playable content.

**Availability:** iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
var isPlayable: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you can use the asset to create an [`AVPlayerItem`](../avplayeritem.md).
