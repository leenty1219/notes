---
title: "overallDurationHint"
path: /documentation/avfoundation/avasset/overalldurationhint
url: https://developer.apple.com/documentation/avfoundation/avasset/overalldurationhint
kind: property
module: AVFoundation
platforms: "iOS 10.2+ (deprecated 16.0), iPadOS 10.2+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12.2+ (deprecated 13.0), tvOS 10.2+ (deprecated 16.0), watchOS 3.2+ (deprecated 9.0)"
---

# overallDurationHint

*Instance Property*

The total duration of fragments that currently exist, or may exist in the future.

**Availability:** iOS 10.2+ (deprecated 16.0), iPadOS 10.2+ (deprecated 16.0), Mac Catalyst 13.1+ (deprecated 16.0), macOS 10.12.2+ (deprecated 13.0), tvOS 10.2+ (deprecated 16.0), watchOS 3.2+ (deprecated 9.0)

```swift
var overallDurationHint: CMTime { get }
```

## Discussion

For QuickTime movie files and MPEG-4 files, the asset retrieves this value from the `mehd` box of the `mvex` box, if present. If no total fragment duration hint is available, the value of this property is [`invalid`](../../coremedia/cmtime/invalid.md).
