---
title: "CLLocationPushServiceError.Code"
path: /documentation/corelocation/cllocationpushserviceerror-swift.struct/code
url: https://developer.apple.com/documentation/corelocation/cllocationpushserviceerror-swift.struct/code
kind: enum
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+"
---

# CLLocationPushServiceError.Code

*Enumeration*

Error codes the location manager returns if starting to monitor for location push notifications fails.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+

```swift
enum Code
```

## Overview

These error codes are returned from [`startMonitoringLocationPushes(completion:)`](../cllocationmanager/startmonitoringlocationpushes(completion_)~f80379.md)

## Topics

### Getting the error code

- [`CLLocationPushServiceError.Code.unknown`](code/unknown.md) — An error code that indicates the app was unable to start the location push service for an unknown reason.
- [`CLLocationPushServiceError.Code.missingPushExtension`](code/missingpushextension.md) — An error code that indicates the app is missing a Location Push Service Extension.
- [`CLLocationPushServiceError.Code.missingPushServerEnvironment`](code/missingpushserverenvironment.md) — An error code that indicates the app is missing an Apple Push Notification service (APNs) environment entitlement.
- [`CLLocationPushServiceError.Code.missingEntitlement`](code/missingentitlement.md) — An error code that indicates the app is missing the entitlement it needs to use the location push service.
- [`CLLocationPushServiceError.Code.unsupportedPlatform`](code/unsupportedplatform.md) — An error code that indicates the location push service isn’t available on this platform.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Location push service extension

- [`Location Push Service Extension`](../../bundleresources/entitlements/com.apple.developer.location.push.md) — An entitlement to enable a location-sharing app to query someone’s location in response to a push notification.
- [`CLLocationPushServiceExtension`](../cllocationpushserviceextension.md) — The interface you adopt in the type that acts as the main entry point for a Location Push Service Extension.
- [`CLLocationPushServiceError`](../cllocationpushserviceerror-swift.struct.md) — Error codes the location manager returns if starting to monitor for location push notifications fails.
- [`CLLocationPushServiceErrorDomain`](../cllocationpushserviceerrordomain.md) — The domain for Location Push Service Extension errors.
