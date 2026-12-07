---
title: "containsFragments"
path: /documentation/avfoundation/avcomposition/containsfragments
url: https://developer.apple.com/documentation/avfoundation/avcomposition/containsfragments
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# containsFragments

*Instance Property*

A Boolean value that indicates whether at least one movie fragment extends the asset.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var containsFragments: Bool { get }
```

## Discussion

For QuickTime movie files and MPEG-4 files, the value is [`true`](../../swift/true.md) if [`canContainFragments`](../avasset/cancontainfragments.md) is [`true`](../../swift/true.md) and at least one `moof` box is present after the `moov` box.

## See Also

### Determining fragment support

- [`canContainFragments`](cancontainfragments.md) — A Boolean value that indicates whether you can extend the asset by fragments.
- [`overallDurationHint`](overalldurationhint.md) — The total duration of fragments that currently exist, or may exist in the future.
