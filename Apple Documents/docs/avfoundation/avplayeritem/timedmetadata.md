---
title: "timedMetadata"
path: /documentation/avfoundation/avplayeritem/timedmetadata
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/timedmetadata
kind: property
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0)"
---

# timedMetadata

*Instance Property*

An array of the most recently encountered timed metadata.

**Availability:** iOS 4.0+ (deprecated 13.0), iPadOS 4.0+ (deprecated 13.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15), tvOS 9.0+ (deprecated 13.0)

```swift
@MainActor var timedMetadata: [AVMetadataItem]? { get }
```

## Return Value

An array of [`AVMetadataItem`](../avmetadataitem.md) or `nil` if no metadata was found.

## Discussion

Prior to the player item loading its media, this property value is `nil`. You can key-value observe this property to monitor when metadata becomes available.
