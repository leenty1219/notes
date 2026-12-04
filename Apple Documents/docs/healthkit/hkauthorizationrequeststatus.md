---
title: "HKAuthorizationRequestStatus"
path: /documentation/healthkit/hkauthorizationrequeststatus
url: https://developer.apple.com/documentation/healthkit/hkauthorizationrequeststatus
kind: enum
module: HealthKit
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+"
---

# HKAuthorizationRequestStatus

*Enumeration*

Values that indicate whether your app needs to request authorization from the user.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 5.0+

```swift
enum HKAuthorizationRequestStatus
```

## Topics

### Statuses

- [`HKAuthorizationRequestStatus.unknown`](hkauthorizationrequeststatus/unknown.md) — The authorization request status could not be determined because an error occurred.
- [`HKAuthorizationRequestStatus.shouldRequest`](hkauthorizationrequeststatus/shouldrequest.md) — The application has not yet requested authorization for all the specified data types.
- [`HKAuthorizationRequestStatus.unnecessary`](hkauthorizationrequeststatus/unnecessary.md) — The application has already requested authorization for all the specified data types.

### Initializers

- [`init(rawValue:)`](hkauthorizationrequeststatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing HealthKit

- [`authorizationStatus(for:)`](hkhealthstore/authorizationstatus(for_)~3243b9.md) — Returns the app’s authorization status for sharing the specified data type.
- [`HKAuthorizationStatus`](hkauthorizationstatus.md) — Constants indicating the authorization status for a particular data type.
- [`getRequestStatusForAuthorization(toShare:read:completion:)`](hkhealthstore/getrequeststatusforauthorization(toshare_read_completion_)~c81b1d.md) — Indicates whether the system presents the user with a permission sheet if your app requests authorization for the provided types.
- [`isHealthDataAvailable()`](hkhealthstore/ishealthdataavailable().md) — Returns a Boolean value that indicates whether HealthKit is available on this device.
- [`supportsHealthRecords()`](hkhealthstore/supportshealthrecords().md) — Returns a Boolean value that indicates whether the current device supports clinical records.
- [`requestAuthorization(toShare:read:completion:)`](hkhealthstore/requestauthorization(toshare_read_completion_)~459cf3.md) — Requests permission to save and read the specified data types.
- [`requestAuthorization(toShare:read:)`](hkhealthstore/requestauthorization(toshare_read_)~7d20e3.md) — Asynchronously requests permission to save and read the specified data types.
- [`requestPerObjectReadAuthorization(for:predicate:completion:)`](hkhealthstore/requestperobjectreadauthorization(for_predicate_completion_)~08d84a.md) — Asynchronously requests permission to read a data type that requires per-object authorization (such as vision prescriptions).
- [`handleAuthorizationForExtension(completion:)`](hkhealthstore/handleauthorizationforextension(completion_)~4722c6.md) — Requests permission to save and read the data types specified by an extension.
- [`authorizationViewControllerPresenter`](hkhealthstore/authorizationviewcontrollerpresenter.md) — The view controller that presents HealthKit authorization sheets.
- [`getEarliestAuthorizedSampleDate(for:completion:)`](hkhealthstore/getearliestauthorizedsampledate(for_completion_)~b9cc13.md) — Returns the earliest date that the person permits your app to read samples for the given data types.
- [`earliestPermittedSampleDate()`](hkhealthstore/earliestpermittedsampledate().md) — Returns the earliest date that the framework permits your app to save or read samples.
