---
title: "AVPlayerItemErrorLogEvent"
path: /documentation/avfoundation/avplayeritemerrorlogevent
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlogevent
kind: class
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerItemErrorLogEvent

*Class*

A single item in a player item’s error log.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVPlayerItemErrorLogEvent
```

## Overview

This object provides properties for accessing the data fields of each log event. Each event is a single entry in an [`AVPlayerItem`](avplayeritem.md) object’s error log.

These properties aren’t observable. For more information about key-value observing, see [Using Key-Value Observing in Swift](../swift/using-key-value-observing-in-swift.md).

## Topics

### Getting information about the event

- [`date`](avplayeritemerrorlogevent/date.md) — The date and time when the error occurred.
- [`uri`](avplayeritemerrorlogevent/uri.md) — The URI of the playback item that had an error.
- [`serverAddress`](avplayeritemerrorlogevent/serveraddress.md) — The IP address of the server that was the source of the error.
- [`playbackSessionID`](avplayeritemerrorlogevent/playbacksessionid.md) — A GUID that identifies the playback session that had an error.
- [`errorStatusCode`](avplayeritemerrorlogevent/errorstatuscode.md) — A unique error code identifier.
- [`errorDomain`](avplayeritemerrorlogevent/errordomain.md) — The domain of the error.
- [`errorComment`](avplayeritemerrorlogevent/errorcomment.md) — A description of the error encountered.
- [`allHTTPResponseHeaderFields`](avplayeritemerrorlogevent/allhttpresponseheaderfields.md) — The HTTP header fields the server returns.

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
- [`AVPlayerItemAccessLogEvent`](avplayeritemaccesslogevent.md) — A single entry in a player item’s access log.
- [`errorLog()`](avplayeritem/errorlog().md) — Returns an object that represents a snapshot of the error log. *(deprecated)*
- [`AVPlayerItemErrorLog`](avplayeritemerrorlog.md) — The error log associated with a player item.
