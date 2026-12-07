---
title: "isDecodable"
path: /documentation/avfoundation/avassettrack/isdecodable
url: https://developer.apple.com/documentation/avfoundation/avassettrack/isdecodable
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 16.0), iPadOS 11.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.13+ (deprecated 13.0), tvOS 11.0+ (deprecated 16.0), watchOS 4.0+ (deprecated 9.0)"
---

# isDecodable

*Instance Property*

A Boolean value that indicates whether the track is decodable in the current environment.

**Availability:** iOS 11.0+ (deprecated 16.0), iPadOS 11.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.13+ (deprecated 13.0), tvOS 11.0+ (deprecated 16.0), watchOS 4.0+ (deprecated 9.0)

```swift
var isDecodable: Bool { get }
```

## Discussion

When this property is [`true`](../../swift/true.md), the system can decode the track, even if decoding may be too slow for real-time playback.
