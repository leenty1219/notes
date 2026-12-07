---
title: "canContainFragments"
path: /documentation/avfoundation/avcomposition/cancontainfragments
url: https://developer.apple.com/documentation/avfoundation/avcomposition/cancontainfragments
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# canContainFragments

*Instance Property*

A Boolean value that indicates whether you can extend the asset by fragments.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var canContainFragments: Bool { get }
```

## Discussion

For QuickTime movie files and MPEG-4 files, the value is [`true`](../../swift/true.md) if an `mvex` box is present in the `moov` box. For those types, the `mvex` box signals the possible presence of later `moof` boxes.

## See Also

### Determining fragment support

- [`containsFragments`](containsfragments.md) — A Boolean value that indicates whether at least one movie fragment extends the asset.
- [`overallDurationHint`](overalldurationhint.md) — The total duration of fragments that currently exist, or may exist in the future.
