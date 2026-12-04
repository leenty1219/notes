---
title: "containsFragments"
path: /documentation/avfoundation/avasset/containsfragments
url: https://developer.apple.com/documentation/avfoundation/avasset/containsfragments
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# containsFragments

*Instance Property*

A Boolean value that indicates whether at least one movie fragment extends the asset.

**Availability:** iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var containsFragments: Bool { get }
```

## Discussion

For QuickTime movie files and MPEG-4 files, the value is [`true`](../../swift/true.md) if [`canContainFragments`](cancontainfragments.md) is [`true`](../../swift/true.md) and at least one `moof` box is present after the `moov` box.
