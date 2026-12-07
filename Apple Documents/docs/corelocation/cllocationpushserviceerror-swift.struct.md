---
title: "CLLocationPushServiceError"
path: /documentation/corelocation/cllocationpushserviceerror-swift.struct
url: https://developer.apple.com/documentation/corelocation/cllocationpushserviceerror-swift.struct
kind: struct
module: Core Location
platforms: "iOS 15.0+, iPadOS 15.0+"
---

# CLLocationPushServiceError

*Structure*

Error codes the location manager returns if starting to monitor for location push notifications fails.

**Availability:** iOS 15.0+, iPadOS 15.0+

```swift
struct CLLocationPushServiceError
```

## Topics

### Getting the error code

- [`unknown`](cllocationpushserviceerror-swift.struct/unknown.md) — An error code that indicates the app was unable to start the location push service for an unknown reason.
- [`missingPushExtension`](cllocationpushserviceerror-swift.struct/missingpushextension.md) — An error code that indicates the app is missing a Location Push Service Extension.
- [`missingPushServerEnvironment`](cllocationpushserviceerror-swift.struct/missingpushserverenvironment.md) — An error code that indicates the app is missing an Apple Push Notification service (APNs) environment entitlement.
- [`missingEntitlement`](cllocationpushserviceerror-swift.struct/missingentitlement.md) — An error code that indicates the app is missing the entitlement it needs to use the location push service.
- [`unsupportedPlatform`](cllocationpushserviceerror-swift.struct/unsupportedplatform.md) — An error code that indicates the location push service isn’t available on this platform.
- [`CLLocationPushServiceError.Code`](cllocationpushserviceerror-swift.struct/code.md) — Error codes the location manager returns if starting to monitor for location push notifications fails.

### Getting the error details

- [`errorDomain`](cllocationpushserviceerror-swift.struct/errordomain.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Location push service extension

- [`Location Push Service Extension`](../bundleresources/entitlements/com.apple.developer.location.push.md) — An entitlement to enable a location-sharing app to query someone’s location in response to a push notification.
- [`CLLocationPushServiceExtension`](cllocationpushserviceextension.md) — The interface you adopt in the type that acts as the main entry point for a Location Push Service Extension.
- [`CLLocationPushServiceErrorDomain`](cllocationpushserviceerrordomain.md) — The domain for Location Push Service Extension errors.
- [`CLLocationPushServiceError.Code`](cllocationpushserviceerror-swift.struct/code.md) — Error codes the location manager returns if starting to monitor for location push notifications fails.
