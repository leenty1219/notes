---
title: "naturalTimeScale"
path: /documentation/avfoundation/avpartialasyncproperty/naturaltimescale
url: https://developer.apple.com/documentation/avfoundation/avpartialasyncproperty/naturaltimescale
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# naturalTimeScale

*Type Property*

The natural time scale of the media that a track references.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
static var naturalTimeScale: AVAsyncProperty<Root, CMTimeScale> { get }
```

## Discussion

Use the [`load(_:isolation:)`](../avasynchronouskeyvalueloading/load(__isolation_)~97ee9f.md) method to retrieve the property value.

## See Also

### Loading temporal information

- [`timeRange`](timerange.md) — The time range of the track within the overall timeline of the asset.
- [`estimatedDataRate`](estimateddatarate.md) — The estimated data rate, in bits per second, of the media that the track references.
