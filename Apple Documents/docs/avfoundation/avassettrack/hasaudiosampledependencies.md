---
title: "hasAudioSampleDependencies"
path: /documentation/avfoundation/avassettrack/hasaudiosampledependencies
url: https://developer.apple.com/documentation/avfoundation/avassettrack/hasaudiosampledependencies
kind: property
module: AVFoundation
platforms: "iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.15+ (deprecated 13.0), tvOS 13.0+ (deprecated 16.0), watchOS 6.0+ (deprecated 9.0)"
---

# hasAudioSampleDependencies

*Instance Property*

A Boolean value that indicates whether the track has sample dependencies.

**Availability:** iOS 13.0+ (deprecated 16.0), iPadOS 13.0+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.15+ (deprecated 13.0), tvOS 13.0+ (deprecated 16.0), watchOS 6.0+ (deprecated 9.0)

```swift
var hasAudioSampleDependencies: Bool { get }
```

## Discussion

The value is always [`false`](../../swift/false.md) for nonaudible media.
