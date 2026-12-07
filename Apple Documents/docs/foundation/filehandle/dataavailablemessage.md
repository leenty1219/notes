---
title: "FileHandle.DataAvailableMessage"
path: /documentation/foundation/filehandle/dataavailablemessage
url: https://developer.apple.com/documentation/foundation/filehandle/dataavailablemessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# FileHandle.DataAvailableMessage

*Structure*

A message a file handle sends when it determines data is available for reading from a file or communications channel.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct DataAvailableMessage
```

## Overview

Before adding an observer for this message type, call either [`waitForDataInBackgroundAndNotify()`](waitfordatainbackgroundandnotify().md) or [`waitForDataInBackgroundAndNotify(forModes:)`](waitfordatainbackgroundandnotify(formodes_)~0cd980.md) on an appropriate [`FileHandle`](../filehandle.md) object.

Observe this message with the identifier [`dataAvailable`](../notificationcenter/messageidentifier/dataavailable.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`FileHandle`](../filehandle.md).

This message interoperates with the notification [`NSFileHandleDataAvailable`](../nsnotification/name-swift.struct/nsfilehandledataavailable.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init()`](dataavailablemessage/init().md) — Creates a message that indicates a file handle has data available for reading.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`FileHandle.ConnectionAcceptedMessage`](connectionacceptedmessage.md) — A message a file handle sends when it creates a socket connection between two processes and creates a file handle for one end of the connection.
- [`FileHandle.ReadCompletionMessage`](readcompletionmessage.md) — A message a file handle sends when it reads the data currently available in a file or a communication channel.
- [`FileHandle.ReadToEndOfFileCompletionMessage`](readtoendoffilecompletionmessage.md) — A message a file handle sends when it reads all data in a file, or another process in a communication channel signals the end of the data.
