---
title: "NotificationCenter.MainActorMessage"
path: /documentation/foundation/notificationcenter/mainactormessage
url: https://developer.apple.com/documentation/foundation/notificationcenter/mainactormessage
kind: protocol
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NotificationCenter.MainActorMessage

*Protocol*

A protocol for creating types that you can post to a notification center and bind to the main actor.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol MainActorMessage : SendableMetatype
```

## Overview

You post types conforming to  `MainActorMessage` to a notification center using `post(_:subject:)` and observe them with `addObserver(of:for:using:)`. The notification center delivers `MainActorMessage` types synchronously when posted.

For types that post on an arbitrary isolation, use [`NotificationCenter.AsyncMessage`](asyncmessage.md).

Each `MainActorMessage` is associated with a specific `Subject` type.

For example, a `MainActorMessage` associated with the type `Event` could use the following declaration:

```swift
struct EventDidStart: NotificationCenter.MainActorMessage {
    typealias Subject = Event
}
```

`MainActorMessage` can use an optional [`NotificationCenter.MessageIdentifier`](messageidentifier.md) type for context-aware observer registration:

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

`MainActorMessage` includes optional interoperability with [`Notification`](../notification.md), enabling posters and observers of both types to pass information.

It does this by offering a [`makeMessage(_:)`](mainactormessage/makemessage(__)~1698cc.md) method that collects values from a [`Notification`](../notification.md)‘s [`userInfo`](../notification/userinfo.md) and populates properties on a new message. In the other direction, a [`makeNotification(_:)`](mainactormessage/makenotification(__)~0026c6.md) method collects the message’s defined properties and loads them into a new notification’s [`userInfo`](../notification/userinfo.md) dictionary.

For example, if there exists a [`Notification`](../notification.md) posted on `MainActor` identified by the [`Notification.Name`](../notification/name-swift.typealias.md) `"eventDidFinish"` with a [`userInfo`](../notification/userinfo.md) dictionary containing the key `"duration"` as an [`NSNumber`](../nsnumber.md), an app could post and observe the notification with the following [`NotificationCenter.MainActorMessage`](mainactormessage.md):

```swift
struct EventDidFinish: NotificationCenter.MainActorMessage {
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

With this definition, an observer for this `MainActorMessage` type receives information even if the poster used the [`Notification`](../notification.md) equivalent, and vice versa.

## Topics

### Declaring the message name and subject

- [`name`](mainactormessage/name.md) — A optional name corresponding to this type, used to interoperate with notification posters and observers.
- [`Subject`](mainactormessage/subject.md) — A type which you can optionally post and observe along with this `MainActorMessage`.

### Converting between messages and notifications

- [`makeMessage(_:)`](mainactormessage/makemessage(__)~1698cc.md) — Converts a posted notification into this main actor message type for any observers.
- [`makeNotification(_:)`](mainactormessage/makenotification(__)~0026c6.md) — Converts a posted main actor message into a notification for any observers.

## Relationships

### Inherits From

- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`Date.SystemClockDidChangeMessage`](../date/systemclockdidchangemessage.md) — A message the system sends when the system clock changes.
- [`FileManager.UbiquityIdentityDidChangeMessage`](../filemanager/ubiquityidentitydidchangemessage.md) — A message a file manager sends after the iCloud (“ubiquity”) identity changes.
- [`Locale.CurrentLocaleDidChangeMessage`](../locale/currentlocaledidchangemessage.md) — A message the system sends when the current locale changes.
- [`NSExtensionContext.DidBecomeActiveMessage`](../nsextensioncontext/didbecomeactivemessage.md) — A message the system sends when the extension’s host app moves from the inactive to the active state.
- [`NSExtensionContext.DidEnterBackgroundMessage`](../nsextensioncontext/didenterbackgroundmessage.md) — A message the system sends when the extension’s host app begins running in the background.
- [`NSExtensionContext.WillEnterForegroundMessage`](../nsextensioncontext/willenterforegroundmessage.md) — A message the system sends when the extension’s host app begins running in the foreground.
- [`NSExtensionContext.WillResignActiveMessage`](../nsextensioncontext/willresignactivemessage.md) — A message the system sends when the extension’s host app moves from the active to the inactive state.
- [`TimeZone.SystemTimeZoneDidChangeMessage`](../timezone/systemtimezonedidchangemessage.md) — A message the system sends when the system time zone changes.
- [`UndoManager.CheckpointMessage`](../undomanager/checkpointmessage.md) — A message that an undo manager sends at certain checkpoints.
- [`UndoManager.DidCloseUndoGroupMessage`](../undomanager/didcloseundogroupmessage.md) — A message that an undo manager sends after closing an undo group.
- [`UndoManager.DidOpenUndoGroupMessage`](../undomanager/didopenundogroupmessage.md) — A message that an undo manager sends after opening an undo group.
- [`UndoManager.DidRedoChangeMessage`](../undomanager/didredochangemessage.md) — A message that an undo manager sends after redoing a change.
- [`UndoManager.DidUndoChangeMessage`](../undomanager/didundochangemessage.md) — A message that an undo manager sends after undoing a change.
- [`UndoManager.WillCloseUndoGroupMessage`](../undomanager/willcloseundogroupmessage.md) — A message that an undo manager sends before closing an undo group.
- [`UndoManager.WillRedoChangeMessage`](../undomanager/willredochangemessage.md) — A message that an undo manager sends before redoing a change.
- [`UndoManager.WillUndoChangeMessage`](../undomanager/willundochangemessage.md) — A message that an undo manager sends before undoing a change.
- [`UserDefaults.SizeLimitExceededMessage`](../userdefaults/sizelimitexceededmessage.md) — A message the system sends when the size of the data in the defaults database exceeds the maximum.

## See Also

### Declaring a message

- [`NotificationCenter.AsyncMessage`](asyncmessage.md) — A protocol for creating types that you can post to a notification center, which posts them to an arbitrary isolation.
