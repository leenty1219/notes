---
title: "AVPlayerItemErrorLog"
path: /documentation/avfoundation/avplayeritemerrorlog
url: https://developer.apple.com/documentation/avfoundation/avplayeritemerrorlog
kind: class
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# AVPlayerItemErrorLog

*Class*

The error log associated with a player item.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
class AVPlayerItemErrorLog
```

## Topics

### Accessing error data

- [`events`](avplayeritemerrorlog/events.md) — A chronologically ordered array of player item error log event objects.
- [`extendedLogData()`](avplayeritemerrorlog/extendedlogdata().md) — Returns a serialized representation of the error log in the Extended Log File Format.
- [`extendedLogDataStringEncoding`](avplayeritemerrorlog/extendedlogdatastringencoding.md) — The string encoding of the extended log data.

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
- [`AVPlayerItemErrorLogEvent`](avplayeritemerrorlogevent.md) — A single item in a player item’s error log.
