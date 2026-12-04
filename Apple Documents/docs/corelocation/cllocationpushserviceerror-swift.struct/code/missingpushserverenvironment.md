---
title: "CLLocationPushServiceError.Code.missingPushServerEnvironment"
path: /documentation/corelocation/cllocationpushserviceerror-swift.struct/code/missingpushserverenvironment
url: https://developer.apple.com/documentation/corelocation/cllocationpushserviceerror-swift.struct/code/missingpushserverenvironment
kind: case
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# CLLocationPushServiceError.Code.missingPushServerEnvironment

*Case*

An error code that indicates the app is missing an Apple Push Notification service (APNs) environment entitlement.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
case missingPushServerEnvironment
```

## Discussion

A Location Push Service Extension requires that your app has the APNs environment entitlement. For more information, see [`APS Environment Entitlement`](../../../bundleresources/entitlements/aps-environment.md).

## See Also

### Getting the error code

- [`CLLocationPushServiceError.Code.unknown`](unknown.md) — An error code that indicates the app was unable to start the location push service for an unknown reason.
- [`CLLocationPushServiceError.Code.missingPushExtension`](missingpushextension.md) — An error code that indicates the app is missing a Location Push Service Extension.
- [`CLLocationPushServiceError.Code.missingEntitlement`](missingentitlement.md) — An error code that indicates the app is missing the entitlement it needs to use the location push service.
- [`CLLocationPushServiceError.Code.unsupportedPlatform`](unsupportedplatform.md) — An error code that indicates the location push service isn’t available on this platform.
