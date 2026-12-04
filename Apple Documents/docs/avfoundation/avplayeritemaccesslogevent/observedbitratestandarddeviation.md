---
title: "observedBitrateStandardDeviation"
path: /documentation/avfoundation/avplayeritemaccesslogevent/observedbitratestandarddeviation
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/observedbitratestandarddeviation
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# observedBitrateStandardDeviation

*Instance Property*

The standard deviation of the observed segment download bit rates.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
var observedBitrateStandardDeviation: Double { get }
```

## Discussion

The value of the property is negative if unknown.

Corresponds to “c-observed-bitrate-sd”.

This property is not compatible with key-value observing.

## See Also

### Getting bit rate log events

- [`observedMaxBitrate`](observedmaxbitrate.md) — The maximum observed segment download bit rate. *(deprecated)*
- [`observedMinBitrate`](observedminbitrate.md) — The minimum observed segment download bit rate. *(deprecated)*
- [`switchBitrate`](switchbitrate.md) — The bandwidth value that causes a switch, up or down, in the item’s quality being played.
- [`indicatedBitrate`](indicatedbitrate.md) — The throughput, in bits per second, required to play the stream, as advertised by the server.
- [`observedBitrate`](observedbitrate.md) — The empirical throughput, in bits per second, across all media downloaded.
- [`averageAudioBitrate`](averageaudiobitrate.md) — The audio track’s average bit rate, in bits per second.
- [`averageVideoBitrate`](averagevideobitrate.md) — The video track’s average bit rate, in bits per second.
- [`indicatedAverageBitrate`](indicatedaveragebitrate.md) — The average throughput, in bits per second, required to play the stream, as advertised by the server.
