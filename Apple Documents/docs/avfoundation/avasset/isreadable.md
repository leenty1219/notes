---
title: "isReadable"
path: /documentation/avfoundation/avasset/isreadable
url: https://developer.apple.com/documentation/avfoundation/avasset/isreadable
kind: property
module: AVFoundation
platforms: "iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# isReadable

*Instance Property*

A Boolean value that indicates whether you can extract the asset’s media data using an asset reader.

**Availability:** iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var isReadable: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you can use [`AVAssetReader`](../avassetreader.md) to extract the asset’s media data.
