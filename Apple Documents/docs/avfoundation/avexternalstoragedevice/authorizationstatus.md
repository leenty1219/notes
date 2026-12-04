---
title: "authorizationStatus"
path: /documentation/avfoundation/avexternalstoragedevice/authorizationstatus
url: https://developer.apple.com/documentation/avfoundation/avexternalstoragedevice/authorizationstatus
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# authorizationStatus

*Type Property*

Your app’s authorization status for the external storage device.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class var authorizationStatus: AVAuthorizationStatus { get }
```

## Discussion

If the value is [`AVAuthorizationStatus.notDetermined`](../avauthorizationstatus/notdetermined.md), you can request access by calling the [`requestAccess(completionHandler:)`](requestaccess(completionhandler_)~de8f25.md) method.
