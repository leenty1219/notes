---
title: "dataAvailable"
path: /documentation/foundation/notificationcenter/messageidentifier/dataavailable
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/dataavailable
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# dataAvailable

*Type Property*

An identifier for a message about a file handle having data available for reading.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var dataAvailable: NotificationCenter.BaseMessageIdentifier<FileHandle.DataAvailableMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`FileHandle.DataAvailableMessage`](../../filehandle/dataavailablemessage.md).

## See Also

### Identifying file handle messages

- [`connectionAccepted`](connectionaccepted.md) — An identifier for a message about a file handle accepting a connection.
- [`readToEndOfFileCompletion`](readtoendoffilecompletion.md) — An identifier for a message about a file handle having reached the end of a file or communication channel.
- [`readCompletion`](readcompletion.md) — An identifier for a message about a file handle having read the currently available data from a file or communication channel.
