---
title: "missingPushExtension"
path: /documentation/corelocation/cllocationpushserviceerror-swift.struct/missingpushextension
url: https://developer.apple.com/documentation/corelocation/cllocationpushserviceerror-swift.struct/missingpushextension
kind: property
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+"
---

# missingPushExtension

*Type Property*

An error code that indicates the app is missing a Location Push Service Extension.

**Availability:** iOS 15.0+, iPadOS 15.0+

```swift
static var missingPushExtension: CLLocationPushServiceError.Code { get }
```

## See Also

### Getting the error code

- [`unknown`](unknown.md) — An error code that indicates the app was unable to start the location push service for an unknown reason.
- [`missingPushServerEnvironment`](missingpushserverenvironment.md) — An error code that indicates the app is missing an Apple Push Notification service (APNs) environment entitlement.
- [`missingEntitlement`](missingentitlement.md) — An error code that indicates the app is missing the entitlement it needs to use the location push service.
- [`unsupportedPlatform`](unsupportedplatform.md) — An error code that indicates the location push service isn’t available on this platform.
- [`CLLocationPushServiceError.Code`](code.md) — Error codes the location manager returns if starting to monitor for location push notifications fails.
