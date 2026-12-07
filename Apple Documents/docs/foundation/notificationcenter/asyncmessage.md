---
title: "NotificationCenter.AsyncMessage"
path: /documentation/foundation/notificationcenter/asyncmessage
url: https://developer.apple.com/documentation/foundation/notificationcenter/asyncmessage
kind: protocol
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NotificationCenter.AsyncMessage

*Protocol*

A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol AsyncMessage : Sendable
```

## Overview

You post types conforming to `AsyncMessage` to a notification center using `post(_:subject:)` and observe them with `addObserver(of:for:using:)`.

The notification center delivers `AsyncMessage` types asynchronously when posted. Asynchronous delivery isn’t suitable for messages with time-critical deliveries, such as a message that must have its observers called before a certain action takes place.

For types that post on the main actor, use [`NotificationCenter.MainActorMessage`](mainactormessage.md).

Each `AsyncMessage` is associated with a specific `Subject` type.

For example, an `AsyncMessage` associated with the type `Event` could use the following declaration:

```swift
struct EventDidStart: NotificationCenter.AsyncMessage {
    typealias Subject = Event
}
```

`AsyncMessage` can use an optional [`NotificationCenter.MessageIdentifier`](messageidentifier.md) type for context-aware observer registration:

```swift
extension NotificationCenter.MessageIdentifier where Self == NotificationCenter.BaseMessageIdentifier<EventDidStart> {
    static var didStart: Self { .init() }
}
```

With this identifier, observers can receive information about a specific instance by registering for this message with a [`NotificationCenter`](../notificationcenter.md):

```swift
let observerToken = NotificationCenter.default.addObserver(of: importantEvent, for: .didStart)
```

Or an observer can receive information about any instance with:

```swift
let observerToken = NotificationCenter.default.addObserver(of: Event.self, for: .didStart)
```

The notification center ties observation the lifetime of the returned [`NotificationCenter.ObservationToken`](observationtoken.md) and automatically de-registers the observer if the token goes out of scope. You can also remove observation explicitly:

```swift
NotificationCenter.default.removeObserver(observerToken)
```

### Notification Interoperability

`AsyncMessage` includes optional interoperability with [`Notification`](../notification.md), enabling posters and observers of both types to pass information.

It does this by offering a [`makeMessage(_:)`](asyncmessage/makemessage(__)~1698cc.md) method that collects values from a [`Notification`](../notification.md)‘s [`userInfo`](../notification/userinfo.md) and populates properties on a new message. In the other direction, a [`makeNotification(_:)`](asyncmessage/makenotification(__)~0026c6.md) method collects the message’s defined properties and loads them into a new notification’s [`userInfo`](../notification/userinfo.md) dictionary.

For example, if there exists a [`Notification`](../notification.md) posted on an arbitrary isolation identified by the [`Notification.Name`](../notification/name-swift.typealias.md) `"eventDidFinish"` with a [`userInfo`](../notification/userinfo.md) dictionary containing the key `"duration"` as an [`NSNumber`](../nsnumber.md), an app could post and observe the notification with the following [`NotificationCenter.AsyncMessage`](asyncmessage.md):

```swift
struct EventDidFinish: NotificationCenter.AsyncMessage {
    typealias Subject = Event
    static var name: Notification.Name { Notification.Name("eventDidFinish") }

    var duration: Int

    static func makeNotification(_ message: Self) -> Notification {
        return Notification(name: Self.name, userInfo: ["duration": NSNumber(message.duration)])
    }

    static func makeMessage(_ notification: Notification) -> Self? {
        guard let userInfo = notification.userInfo,
              let duration = userInfo["duration"] as? Int
        else {
            return nil
        }

        return Self(duration: duration)
    }
}
```

With this definition, an observer for this `AsyncMessage` type receives information even if the poster used the [`Notification`](../notification.md) equivalent, and vice versa.

## Topics

### Declaring the message name and subject

- [`name`](asyncmessage/name.md) — A optional name corresponding to this type, used to interoperate with notification posters and observers.
- [`Subject`](asyncmessage/subject.md) — A type which you can optionally post and observe along with this `AsyncMessage`.

### Converting between messages and notifications

- [`makeMessage(_:)`](asyncmessage/makemessage(__)~1698cc.md) — Converts a posted notification into this asynchronous message type for any observers.
- [`makeNotification(_:)`](asyncmessage/makenotification(__)~0026c6.md) — Converts a posted asynchronous message into a notification for any observers.

## Relationships

### Inherits From

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Bundle.DidLoadMessage`](../bundle/didloadmessage.md) — A message a bundle sends when it dynamically loads a class.
- [`Calendar.CalendarDayChangedMessage`](../calendar/calendardaychangedmessage.md) — A message sent by a calendar when the system’s calendar day changes, as determined by the system calendar, locale, and time zone.
- [`FileHandle.ConnectionAcceptedMessage`](../filehandle/connectionacceptedmessage.md) — A message a file handle sends when it creates a socket connection between two processes and creates a file handle for one end of the connection.
- [`FileHandle.DataAvailableMessage`](../filehandle/dataavailablemessage.md) — A message a file handle sends when it determines data is available for reading from a file or communications channel.
- [`FileHandle.ReadCompletionMessage`](../filehandle/readcompletionmessage.md) — A message a file handle sends when it reads the data currently available in a file or a communication channel.
- [`FileHandle.ReadToEndOfFileCompletionMessage`](../filehandle/readtoendoffilecompletionmessage.md) — A message a file handle sends when it reads all data in a file, or another process in a communication channel signals the end of the data.
- [`HTTPCookieStorage.CookiesChangedMessage`](../httpcookiestorage/cookieschangedmessage.md) — A message a cookie storage instance sends when its cookies change.
- [`NSBundleResourceRequest.LowDiskSpaceMessage`](../nsbundleresourcerequest/lowdiskspacemessage.md) — A message the system sends when it detects the amount of available disk space getting low. *(deprecated)*
- [`NSMetadataQuery.DidFinishGatheringMessage`](../nsmetadataquery/didfinishgatheringmessage.md) — A message a metadata query sends when it finishes the initial result-gathering phase of the query.
- [`NSMetadataQuery.DidStartGatheringMessage`](../nsmetadataquery/didstartgatheringmessage.md) — A message a metadata query sends when it starts the initial result-gathering phase of the query.
- [`Port.DidBecomeInvalidMessage`](../port/didbecomeinvalidmessage.md) — A message the system sends when a port becomes invalid.
- [`Process.DidTerminateMessage`](../process/didterminatemessage.md) — A message the system sends when a task stops operation.
- [`ProcessInfo.PowerStateDidChangeMessage`](../processinfo/powerstatedidchangemessage.md) — A message the system sends when the device’s power state changes.
- [`ProcessInfo.ThermalStateDidChangeMessage`](../processinfo/thermalstatedidchangemessage.md) — A message the system sends when the device’s thermal state changes.
- [`UserDefaults.DidChangeMessage`](../userdefaults/didchangemessage.md) — A message the system sends when a user-defaults setting changes.

## See Also

### Declaring a message

- [`NotificationCenter.MainActorMessage`](mainactormessage.md) — A protocol for creating types that you can post to a notification center and bind to the main actor.
