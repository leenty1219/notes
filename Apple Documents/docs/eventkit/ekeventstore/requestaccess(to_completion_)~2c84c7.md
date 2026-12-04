---
title: "requestAccess(to:completion:)"
path: /documentation/eventkit/ekeventstore/requestaccess(to:completion:)
url: https://developer.apple.com/documentation/eventkit/ekeventstore/requestaccess(to:completion:)
kind: method
module: EventKit
platforms: "iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 10.0)"
---

# requestAccess(to:completion:)

*Instance Method*

Prompts the person using your app to grant or deny access to event or reminder data.

**Availability:** iOS 6.0+ (deprecated 17.0), iPadOS 6.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), visionOS 1.0+ (deprecated 1.0), watchOS 1.0+ (deprecated 10.0)

```swift
func requestAccess(to entityType: EKEntityType, completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func requestAccess(to entityType: EKEntityType) async throws -> Bool
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `entityType`: The event or reminder entity type.
- `completion`: The block to call when the request completes.

## Discussion

In iOS 6 and later, requesting access to an event store asynchronously prompts your users for permission to use their data. The user is only prompted the first time your app requests access to an entity type; any subsequent instantiations of `EKEventStore` uses existing permissions. When the user taps to grant or deny access, the completion handler will be called on an arbitrary queue. Your app isn’t blocked while the user decides to grant or deny permission.

After users choose their permission level, the event store either calls the completion handler or broadcasts an [`EKEventStoreChangedNotification`](../ekeventstorechangednotification.md). The completion handler is called on iOS 6 and later, and the notification is broadcasted on iOS 5. Because users may deny access to the event store, your app should handle an empty data case.

> **Important**
>
>  If your app has never requested access before, you must request access to events or reminders before attempting to fetch or create them. If you request data before prompting the user for access with this method, you’ll need to reset the event store with the [`reset()`](reset().md) method in order to start receiving data after the user grants access.
