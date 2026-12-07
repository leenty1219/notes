---
title: "FileHandle.ReadToEndOfFileCompletionMessage"
path: /documentation/foundation/filehandle/readtoendoffilecompletionmessage
url: https://developer.apple.com/documentation/foundation/filehandle/readtoendoffilecompletionmessage
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# FileHandle.ReadToEndOfFileCompletionMessage

*Structure*

A message a file handle sends when it reads all data in a file, or another process in a communication channel signals the end of the data.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct ReadToEndOfFileCompletionMessage
```

## Overview

Before adding an observer for this message type, call either [`readToEndOfFileInBackgroundAndNotify()`](readtoendoffileinbackgroundandnotify().md) or [`readToEndOfFileInBackgroundAndNotify(forModes:)`](readtoendoffileinbackgroundandnotify(formodes_)~8e695d.md) on an appropriate [`FileHandle`](../filehandle.md) object.

Observe this message with the identifier [`readToEndOfFileCompletion`](../notificationcenter/messageidentifier/readtoendoffilecompletion.md), or specify its type directly to the `addObserver(of:for:using:)` method. The [`Subject`](../notificationcenter/mainactormessage/subject.md) of this message type is [`FileHandle`](../filehandle.md).

This message interoperates with the notification [`NSFileHandleReadToEndOfFileCompletion`](../nsnotification/name-swift.struct/nsfilehandlereadtoendoffilecompletion.md). The system notifies observers of the message when the [`NotificationCenter`](../notificationcenter.md) posts the notification. Similarly, the system notifies observers of the notification when it posts the message.

## Topics

### Creating a message

- [`init(dataItem:)`](readtoendoffilecompletionmessage/init(dataitem_)~6752b8.md) — Creates a message that indicates a file handle reached the end of a file or the data.

### Working with message properties

- [`dataItem`](readtoendoffilecompletionmessage/dataitem.md) — A result that contains either the data read or an error.

## Relationships

### Conforms To

- [`NotificationCenter.AsyncMessage`](../notificationcenter/asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with notification messages

- [`FileHandle.ConnectionAcceptedMessage`](connectionacceptedmessage.md) — A message a file handle sends when it creates a socket connection between two processes and creates a file handle for one end of the connection.
- [`FileHandle.DataAvailableMessage`](dataavailablemessage.md) — A message a file handle sends when it determines data is available for reading from a file or communications channel.
- [`FileHandle.ReadCompletionMessage`](readcompletionmessage.md) — A message a file handle sends when it reads the data currently available in a file or a communication channel.
