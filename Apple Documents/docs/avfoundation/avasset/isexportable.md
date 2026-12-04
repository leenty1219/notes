---
title: "isExportable"
path: /documentation/avfoundation/avasset/isexportable
url: https://developer.apple.com/documentation/avfoundation/avasset/isexportable
kind: property
module: AVFoundation
platforms: "iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# isExportable

*Instance Property*

A Boolean value that indicates whether you can export this asset using an export session.

**Availability:** iOS 4.3+ (deprecated 16.0), iPadOS 4.3+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.7+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var isExportable: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you can export the asset using [`AVAssetExportSession`](../avassetexportsession.md).
