---
title: "CLAuthorizationStatus"
path: /documentation/corelocation/clauthorizationstatus
url: https://developer.apple.com/documentation/corelocation/clauthorizationstatus
kind: enum
module: Core Location
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# CLAuthorizationStatus

*Enumeration*

Constants that indicate the app’s authorization to use location services.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum CLAuthorizationStatus
```

## Overview

Handle changes to authorization status in your location manager’s delegate method, [`locationManager(_:didChangeAuthorization:)`](cllocationmanagerdelegate/locationmanager(__didchangeauthorization_)~540dbe.md).

## Topics

### Getting the authorization status

- [`CLAuthorizationStatus.notDetermined`](clauthorizationstatus/notdetermined.md) — The user has not chosen whether the app can use location services.
- [`CLAuthorizationStatus.restricted`](clauthorizationstatus/restricted.md) — The app is not authorized to use location services.
- [`CLAuthorizationStatus.denied`](clauthorizationstatus/denied.md) — The user denied the use of location services for the app or they are disabled globally in Settings.
- [`authorized`](clauthorizationstatus/authorized.md) — The user authorized the app to use location services. *(deprecated)*
- [`CLAuthorizationStatus.authorizedAlways`](clauthorizationstatus/authorizedalways.md) — The user authorized the app to start location services at any time.
- [`CLAuthorizationStatus.authorizedWhenInUse`](clauthorizationstatus/authorizedwheninuse.md) — The user authorized the app to start location services while it is in use.

### Initializers

- [`init(rawValue:)`](clauthorizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorization

- [Requesting authorization to use location services](requesting-authorization-to-use-location-services.md) — Obtain authorization to use location services and manage changes to your app’s authorization status.
- [Suspending authorization requests](suspending-authorization-requests.md) — Defer the system’s authorization request dialog until your app is ready.
- [`CLAccuracyAuthorization`](claccuracyauthorization.md) — Constants that indicate the level of location accuracy the app has authorization to use.
- [`NSLocationAlwaysAndWhenInUseUsageDescription`](../bundleresources/information-property-list/nslocationalwaysandwheninuseusagedescription.md) — A message that tells people why the app is requesting access to their location information at all times.
- [`NSLocationWhenInUseUsageDescription`](../bundleresources/information-property-list/nslocationwheninuseusagedescription.md) — A message that tells people why the app is requesting access to their location information while the app is running in the foreground.
- [`NSLocationUsageDescription`](../bundleresources/information-property-list/nslocationusagedescription.md) — A message that tells people why the app is requesting access to their location information. *(deprecated)*
- [`NSLocationDefaultAccuracyReduced`](../bundleresources/information-property-list/nslocationdefaultaccuracyreduced.md) — A Boolean value that indicates whether the app requests reduced location accuracy by default.
- [`NSLocationAlwaysUsageDescription`](../bundleresources/information-property-list/nslocationalwaysusagedescription.md) — A message that tells people why the app is requesting access to their location at all times. *(deprecated)*
