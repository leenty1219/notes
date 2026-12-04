---
title: "canContainFragments"
path: /documentation/avfoundation/avasset/cancontainfragments
url: https://developer.apple.com/documentation/avfoundation/avasset/cancontainfragments
kind: property
module: AVFoundation
platforms: "iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)"
---

# canContainFragments

*Instance Property*

A Boolean value that indicates whether you can extend the asset by fragments.

**Availability:** iOS 9.0+ (deprecated 16.0), iPadOS 9.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.11+ (deprecated 13.0), tvOS 9.0+ (deprecated 16.0)

```swift
var canContainFragments: Bool { get }
```

## Discussion

For QuickTime movie files and MPEG-4 files, the value is [`true`](../../swift/true.md) if an `mvex` box is present in the `moov` box. For those types, the `mvex` box signals the possible presence of later `moof` boxes.
