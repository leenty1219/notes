---
title: "observedBitrate"
path: /documentation/avfoundation/avplayeritemaccesslogevent/observedbitrate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/observedbitrate
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# observedBitrate

*Instance Property*

The empirical throughput, in bits per second, across all media downloaded.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var observedBitrate: Double { get }
```

## Discussion

The property corresponds to “c-observed-bitrate”.

The value of this property is negative if unknown.

This property is not compatible with key-value observing.

## See Also

### Getting bit rate log events

- [`observedBitrateStandardDeviation`](observedbitratestandarddeviation.md) — The standard deviation of the observed segment download bit rates.
- [`observedMaxBitrate`](observedmaxbitrate.md) — The maximum observed segment download bit rate. *(deprecated)*
- [`observedMinBitrate`](observedminbitrate.md) — The minimum observed segment download bit rate. *(deprecated)*
- [`switchBitrate`](switchbitrate.md) — The bandwidth value that causes a switch, up or down, in the item’s quality being played.
- [`indicatedBitrate`](indicatedbitrate.md) — The throughput, in bits per second, required to play the stream, as advertised by the server.
- [`averageAudioBitrate`](averageaudiobitrate.md) — The audio track’s average bit rate, in bits per second.
- [`averageVideoBitrate`](averagevideobitrate.md) — The video track’s average bit rate, in bits per second.
- [`indicatedAverageBitrate`](indicatedaveragebitrate.md) — The average throughput, in bits per second, required to play the stream, as advertised by the server.
