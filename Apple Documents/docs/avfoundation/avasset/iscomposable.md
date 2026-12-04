---
title: "isComposable"
path: /documentation/avfoundation/avasset/iscomposable
url: https://developer.apple.com/documentation/avfoundation/avasset/iscomposable
kind: property
module: AVFoundation
platforms: "iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)"
---

# isComposable

*Instance Property*

A Boolean value that indicates whether you can use the asset as a segment of a composition track.

**Availability:** iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0), watchOS 1.0+ (deprecated 9.0)

```swift
var isComposable: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) you can use the asset as a segment within an [`AVCompositionTrack`](../avcompositiontrack.md) object.
