---
title: "messages(of:for:bufferSize:)"
path: /documentation/foundation/notificationcenter/messages(of:for:buffersize:)-623kg
url: https://developer.apple.com/documentation/foundation/notificationcenter/messages(of:for:buffersize:)-623kg
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# messages(of:for:bufferSize:)

*Instance Method*

Returns an asynchronous sequence of messages produced by this center for a given subject and message type.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
func messages<Message>(of subject: Message.Subject? = nil, for messageType: Message.Type, bufferSize limit: Int = 10) -> some Sendable & AsyncSequence<Message, Never> where Message : NotificationCenter.AsyncMessage, Message.Subject : AnyObject

```

## Parameters

- `subject`: The subject to observe. Specify a metatype to observe all values for a given type.
- `messageType`: The message type to be observed.
- `limit`: The maximum number of messages allowed to buffer.

## Return Value

An asynchronous sequence of messages produced by this center.

## See Also

### Receiving notifications as asynchronous sequences

- [`messages(of:for:bufferSize:)`](messages(of_for_buffersize_)-4tof0~6c7def.md) — Returns an asynchronous sequence of messages produced by this center for a given subject and identifier.
- [`messages(of:for:bufferSize:)`](messages(of_for_buffersize_)-1ub69~3a51c1.md) — Returns an asynchronous sequence of messages produced by this center for a given subject type and identifier.
