---
title: "indicatedAverageBitrate"
path: /documentation/avfoundation/avplayeritemaccesslogevent/indicatedaveragebitrate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/indicatedaveragebitrate
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# indicatedAverageBitrate

*Instance Property*

The average throughput, in bits per second, required to play the stream, as advertised by the server.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
var indicatedAverageBitrate: Double { get }
```

## Discussion

The property corresponds to “sc-indicated-avg-bitrate”.

The value of this property is negative if unknown.

This property is not compatible with key-value observing.

## See Also

### Getting bit rate log events

- [`observedBitrateStandardDeviation`](observedbitratestandarddeviation.md) — The standard deviation of the observed segment download bit rates.
- [`observedMaxBitrate`](observedmaxbitrate.md) — The maximum observed segment download bit rate. *(deprecated)*
- [`observedMinBitrate`](observedminbitrate.md) — The minimum observed segment download bit rate. *(deprecated)*
- [`switchBitrate`](switchbitrate.md) — The bandwidth value that causes a switch, up or down, in the item’s quality being played.
- [`indicatedBitrate`](indicatedbitrate.md) — The throughput, in bits per second, required to play the stream, as advertised by the server.
- [`observedBitrate`](observedbitrate.md) — The empirical throughput, in bits per second, across all media downloaded.
- [`averageAudioBitrate`](averageaudiobitrate.md) — The audio track’s average bit rate, in bits per second.
- [`averageVideoBitrate`](averagevideobitrate.md) — The video track’s average bit rate, in bits per second.
