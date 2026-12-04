---
title: "BackgroundTask"
path: /documentation/swiftui/backgroundtask
url: https://developer.apple.com/documentation/swiftui/backgroundtask
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# BackgroundTask

*Structure*

The kinds of background tasks that your app or extension can handle.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct BackgroundTask<Request, Response>
```

## Overview

Use a value of this type with the [`backgroundTask(_:action:)`](scene/backgroundtask(__action_)~7bd151.md) scene modifier to create a handler for background tasks that the system sends to your app or extension. For example, you can use [`urlSession`](backgroundtask/urlsession.md) to define an asynchronous closure that the system calls when it launches your app or extension to handle a response from a background [`URLSession`](../foundation/urlsession.md).

## Topics

### Refreshing the app

- [`appRefresh(_:)`](backgroundtask/apprefresh(__)~6389cc.md) — A task that updates your app’s state in the background for a matching identifier.
- [`appRefresh`](backgroundtask/apprefresh.md) — A task that updates your app’s state in the background. *(deprecated)*

### Receiving connectivity updates

- [`bluetoothAlert`](backgroundtask/bluetoothalert.md) — A background task used to receive critical alerts from paired bluetooth accessories.
- [`watchConnectivity`](backgroundtask/watchconnectivity.md) — A background task used to receive background updates from the Watch Connectivity framework.

### Responding to URL sessions

- [`urlSession`](backgroundtask/urlsession.md) — A task that responds to background URL sessions.
- [`urlSession(_:)`](backgroundtask/urlsession(__)~fa6b83.md) — A task that responds to background URL sessions matching the given identifier.
- [`urlSession(matching:)`](backgroundtask/urlsession(matching_)~f06705.md) — A task that responds to background URL sessions matching the given predicate.

### Updating intents and shortcuts

- [`intentDidRun`](backgroundtask/intentdidrun.md) — A background task used to update your app after a SiriKit intent runs.
- [`relevantShortcut`](backgroundtask/relevantshortcut.md) — A background task used to periodically donate relevant Siri shortcuts.

### Processing tasks

- [`processingTask(_:)`](backgroundtask/processingtask(__)~c0564e.md) — A task that processes tasks in the background.

### Deprecated symbols

- [`snapshot`](backgroundtask/snapshot.md) — A background task used to update your app’s user interface in preparation for a snapshot.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling background tasks

- [`backgroundTask(_:action:)`](scene/backgroundtask(__action_)~7bd151.md) — Runs the specified action when the system provides a background task.
- [`SnapshotData`](snapshotdata.md) — The associated data of a snapshot background task.
- [`SnapshotResponse`](snapshotresponse.md) — Your application’s response to a snapshot background task.
