---
title: "init(fromRemoteNotificationDictionary:)"
path: /documentation/cloudkit/cknotification/init(fromremotenotificationdictionary:)
url: https://developer.apple.com/documentation/cloudkit/cknotification/init(fromremotenotificationdictionary:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(fromRemoteNotificationDictionary:)

*Initializer*

Creates a new notification using the specified payload data.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
convenience init?(fromRemoteNotificationDictionary notificationDictionary: [AnyHashable : Any])
```

## Parameters

- `notificationDictionary`: The push notification’s payload data. Use the dictionary that the system provides to your app delegate’s [`application(_:didReceiveRemoteNotification:fetchCompletionHandler:)`](../../uikit/uiapplicationdelegate/application(__didreceiveremotenotification_fetchcompletionhandler_)~dee8a8.md) method. This parameter must not be `nil`.
