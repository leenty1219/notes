---
title: "canContainFragments"
path: /documentation/avfoundation/avpartialasyncproperty/cancontainfragments
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/cancontainfragments
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# canContainFragments

*Type Property*

A Boolean value that indicates whether you can extend the asset by fragments.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static var canContainFragments: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

For QuickTime movie files and MPEG-4 files, the value is [`true`](../../swift/true.md) if an `mvex` box is present in the `moov` box. For those types, the `mvex` box signals the possible presence of later `moof` boxes.

## See Also

### Loading fragment support

- [`containsFragments`](containsfragments.md) — A Boolean value that indicates whether at least one movie fragment extends the asset.
- [`overallDurationHint`](overalldurationhint.md) — A hint to the total duration of fragments that currently exist or may exist in the future.
