---
title: "variants"
path: /documentation/avfoundation/avpartialasyncproperty/variants
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/variants
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# variants

*Type Property*

An array of variants that an asset contains.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var variants: AVAsyncProperty<Root, [AVAssetVariant]> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

Some variants may not be playable according to the current device configuration.
