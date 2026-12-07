---
title: "serviceExtensionWillTerminate()"
path: /documentation/corelocation/cllocationpushserviceextension/serviceextensionwillterminate()
url: https://developer.apple.com/documentation/corelocation/cllocationpushserviceextension/serviceextensionwillterminate()
kind: method
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# serviceExtensionWillTerminate()

*Instance Method*

Notifies your app extension that the system is about to terminate the extension because it’s taking too long to complete its task.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
optional func serviceExtensionWillTerminate()
```

## Discussion

If your [`didReceiveLocationPushPayload(_:completion:)`](didreceivelocationpushpayload(__completion_)~8e8c71.md) method takes too long to collect a location and call its completion block, the system calls this method on the main thread. Use this method to execute the completion block from [`didReceiveLocationPushPayload(_:completion:)`](didreceivelocationpushpayload(__completion_)~8e8c71.md) as quickly as possible.
