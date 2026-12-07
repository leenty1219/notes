---
title: "observedMaxBitrate"
path: /documentation/avfoundation/avplayeritemaccesslogevent/observedmaxbitrate
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent/observedmaxbitrate
kind: property
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 15.0), iPadOS 7.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.9+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), watchOS 1.0+ (deprecated 8.0)"
---

# observedMaxBitrate

*Instance Property*

The maximum observed segment download bit rate.

**Availability:** iOS 7.0+ (deprecated 15.0), iPadOS 7.0+ (deprecated 15.0), Mac Catalyst 13.1+ (deprecated 15.0), macOS 10.9+ (deprecated 12.0), tvOS 9.0+ (deprecated 15.0), watchOS 1.0+ (deprecated 8.0)

```swift
var observedMaxBitrate: Double { get }
```

## Discussion

The value of the property is negative if unknown.

Corresponds to “c-observed-max-bitrate”.

This property is not compatible with key-value observing.

## See Also

### Getting bit rate log events

- [`observedBitrateStandardDeviation`](observedbitratestandarddeviation.md) — The standard deviation of the observed segment download bit rates.
- [`observedMinBitrate`](observedminbitrate.md) — The minimum observed segment download bit rate. *(deprecated)*
- [`switchBitrate`](switchbitrate.md) — The bandwidth value that causes a switch, up or down, in the item’s quality being played.
- [`indicatedBitrate`](indicatedbitrate.md) — The throughput, in bits per second, required to play the stream, as advertised by the server.
- [`observedBitrate`](observedbitrate.md) — The empirical throughput, in bits per second, across all media downloaded.
- [`averageAudioBitrate`](averageaudiobitrate.md) — The audio track’s average bit rate, in bits per second.
- [`averageVideoBitrate`](averagevideobitrate.md) — The video track’s average bit rate, in bits per second.
- [`indicatedAverageBitrate`](indicatedaveragebitrate.md) — The average throughput, in bits per second, required to play the stream, as advertised by the server.
