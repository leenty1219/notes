---
title: "containsFragments"
path: /documentation/avfoundation/avpartialasyncproperty/containsfragments
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/containsfragments
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+"
---

# containsFragments

*Type Property*

A Boolean value that indicates whether at least one movie fragment extends the asset.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+

```swift
static var containsFragments: AVAsyncProperty<Root, Bool> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

For QuickTime movie files and MPEG-4 files, the value of this property is [`true`](../../swift/true.md) if [`canContainFragments`](../avasset/cancontainfragments.md) is [`true`](../../swift/true.md) and at least one `moof` box is present after the `moov` box.

## See Also

### Loading fragment support

- [`canContainFragments`](cancontainfragments.md) — A Boolean value that indicates whether you can extend the asset by fragments.
- [`overallDurationHint`](overalldurationhint.md) — A hint to the total duration of fragments that currently exist or may exist in the future.
