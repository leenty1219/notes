---
title: "forceSDR"
path: /documentation/avfoundation/avassetimagegenerator/dynamicrangepolicy-swift.struct/forcesdr
url: https://developer.apple.com/documentation/avfoundation/avassetimagegenerator/dynamicrangepolicy-swift.struct/forcesdr
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+"
---

# forceSDR

*Type Property*

A policy that forces conversion to standard dynamic range.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+

```swift
static let forceSDR: AVAssetImageGenerator.DynamicRangePolicy
```

## Discussion

This policy converts PQ or HLG transfer functions to 709, while maintaining color primaries and matrix.

## See Also

### Policies

- [`matchSource`](matchsource.md) — A policy that preserves the color parameters of the source media.
