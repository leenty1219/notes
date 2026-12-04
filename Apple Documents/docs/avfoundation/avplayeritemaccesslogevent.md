---
title: "AVPlayerItemAccessLogEvent"
path: /documentation/avfoundation/avplayeritemaccesslogevent
url: https://developer.apple.com/documentation/avfoundation/avplayeritemaccesslogevent
kind: class
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerItemAccessLogEvent

*Class*

A single entry in a player item’s access log.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVPlayerItemAccessLogEvent
```

## Overview

This object provides named properties for accessing the data fields of each log event. Each event is a single entry in an [`AVPlayerItem`](avplayeritem.md) object’s access log.

These properties aren’t observable. For more information about key-value observing, see [Using Key-Value Observing in Swift](../swift/using-key-value-observing-in-swift.md).

## Topics

### Getting server-related log events

- [`uri`](avplayeritemaccesslogevent/uri.md) — The URI of the playback item.
- [`serverAddress`](avplayeritemaccesslogevent/serveraddress.md) — The IP address of the server that was the source of the last delivered media segment.
- [`numberOfServerAddressChanges`](avplayeritemaccesslogevent/numberofserveraddresschanges.md) — A count of changes to the server address over the last uninterrupted period of playback.
- [`mediaRequestsWWAN`](avplayeritemaccesslogevent/mediarequestswwan.md) — The number of network read requests over a WWAN.
- [`transferDuration`](avplayeritemaccesslogevent/transferduration.md) — The accumulated duration, in seconds, of active network transfer of bytes.
- [`numberOfBytesTransferred`](avplayeritemaccesslogevent/numberofbytestransferred.md) — The accumulated number of bytes transferred by the item.
- [`numberOfMediaRequests`](avplayeritemaccesslogevent/numberofmediarequests.md) — The number of media read requests from the server to this client.

### Getting playback-related log events

- [`playbackStartDate`](avplayeritemaccesslogevent/playbackstartdate.md) — The date and time at which playback began for this event.
- [`playbackSessionID`](avplayeritemaccesslogevent/playbacksessionid.md) — A GUID that identifies the playback session.
- [`playbackStartOffset`](avplayeritemaccesslogevent/playbackstartoffset.md) — The offset, in seconds, in the playlist where the last uninterrupted period of playback began.
- [`playbackType`](avplayeritemaccesslogevent/playbacktype.md) — The playback type.
- [`startupTime`](avplayeritemaccesslogevent/startuptime.md) — The accumulated duration, in seconds, until the player item is ready to play.
- [`durationWatched`](avplayeritemaccesslogevent/durationwatched.md) — The accumulated duration, in seconds, of the media played.
- [`numberOfDroppedVideoFrames`](avplayeritemaccesslogevent/numberofdroppedvideoframes.md) — The total number of dropped video frames
- [`numberOfStalls`](avplayeritemaccesslogevent/numberofstalls.md) — The total number of playback stalls encountered.
- [`numberOfSegmentsDownloaded`](avplayeritemaccesslogevent/numberofsegmentsdownloaded.md) — A count of the media segments downloaded from the server to this client. *(deprecated)*
- [`segmentsDownloadedDuration`](avplayeritemaccesslogevent/segmentsdownloadedduration.md) — The accumulated duration, in seconds, of the media segments downloaded.
- [`downloadOverdue`](avplayeritemaccesslogevent/downloadoverdue.md) — The total number of times that downloading the segments took too long.

### Getting bit rate log events

- [`observedBitrateStandardDeviation`](avplayeritemaccesslogevent/observedbitratestandarddeviation.md) — The standard deviation of the observed segment download bit rates.
- [`observedMaxBitrate`](avplayeritemaccesslogevent/observedmaxbitrate.md) — The maximum observed segment download bit rate. *(deprecated)*
- [`observedMinBitrate`](avplayeritemaccesslogevent/observedminbitrate.md) — The minimum observed segment download bit rate. *(deprecated)*
- [`switchBitrate`](avplayeritemaccesslogevent/switchbitrate.md) — The bandwidth value that causes a switch, up or down, in the item’s quality being played.
- [`indicatedBitrate`](avplayeritemaccesslogevent/indicatedbitrate.md) — The throughput, in bits per second, required to play the stream, as advertised by the server.
- [`observedBitrate`](avplayeritemaccesslogevent/observedbitrate.md) — The empirical throughput, in bits per second, across all media downloaded.
- [`averageAudioBitrate`](avplayeritemaccesslogevent/averageaudiobitrate.md) — The audio track’s average bit rate, in bits per second.
- [`averageVideoBitrate`](avplayeritemaccesslogevent/averagevideobitrate.md) — The video track’s average bit rate, in bits per second.
- [`indicatedAverageBitrate`](avplayeritemaccesslogevent/indicatedaveragebitrate.md) — The average throughput, in bits per second, required to play the stream, as advertised by the server.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing logging information

- [`accessLog()`](avplayeritem/accesslog().md) — Returns an object that represents a snapshot of the network access log. *(deprecated)*
- [`AVPlayerItemAccessLog`](avplayeritemaccesslog.md) — An object used to retrieve the access log associated with a player item.
- [`errorLog()`](avplayeritem/errorlog().md) — Returns an object that represents a snapshot of the error log. *(deprecated)*
- [`AVPlayerItemErrorLog`](avplayeritemerrorlog.md) — The error log associated with a player item.
- [`AVPlayerItemErrorLogEvent`](avplayeritemerrorlogevent.md) — A single item in a player item’s error log.
