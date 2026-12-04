---
title: "HKError.Code"
path: /documentation/healthkit/hkerror/code
url: https://developer.apple.com/documentation/healthkit/hkerror/code
kind: enum
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKError.Code

*Enumeration*

Error codes returned by HealthKit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum Code
```

## Mentioned in

- [Executing Statistics Collection Queries](../executing-statistics-collection-queries.md)

## Topics

### Errors

- [`HKError.Code.errorHealthDataUnavailable`](code/errorhealthdataunavailable.md) — HealthKit accessed on an unsupported device, such as an iPad.
- [`HKError.Code.errorHealthDataRestricted`](code/errorhealthdatarestricted.md) — A Mobile Device Management (MDM) profile restricts the use of HealthKit on this device.
- [`HKError.Code.errorInvalidArgument`](code/errorinvalidargument.md) — The app passed an invalid argument to the HealthKit API.
- [`HKError.Code.errorAuthorizationDenied`](code/errorauthorizationdenied.md) — The user hasn’t given the app permission to save data.
- [`HKError.Code.errorAuthorizationNotDetermined`](code/errorauthorizationnotdetermined.md) — The app hasn’t yet asked the user for the authorization required to complete the task.
- [`HKError.Code.errorRequiredAuthorizationDenied`](code/errorrequiredauthorizationdenied.md) — The user hasn’t granted the application authorization to access all the required clinical record types.
- [`HKError.Code.errorDatabaseInaccessible`](code/errordatabaseinaccessible.md) — The HealthKit data is unavailable because it’s protected and the device is locked.
- [`HKError.Code.errorUserCanceled`](code/errorusercanceled.md) — The user canceled the operation.
- [`HKError.Code.errorAnotherWorkoutSessionStarted`](code/erroranotherworkoutsessionstarted.md) — Another app started a workout session.
- [`HKError.Code.errorUserExitedWorkoutSession`](code/erroruserexitedworkoutsession.md) — The user exited your application while a workout session was running.
- [`HKError.Code.errorNoData`](code/errornodata.md) — Data is unavailable for the requested query and predicate.

### Enumeration Cases

- [`HKError.Code.errorBackgroundWorkoutSessionNotAllowed`](code/errorbackgroundworkoutsessionnotallowed.md)
- [`HKError.Code.errorDataSizeExceeded`](code/errordatasizeexceeded.md)
- [`HKError.Code.errorNotPermissibleForGuestUserMode`](code/errornotpermissibleforguestusermode.md) — The app attempted to write HealthKit data while in a Guest User session in visionOS.
- [`HKError.Code.errorWorkoutActivityNotAllowed`](code/errorworkoutactivitynotallowed.md)
- [`HKError.Code.unknownError`](code/unknownerror.md)

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

### Type Properties

- [`noError`](code/noerror.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`HKError`](../hkerror.md) — An error returned from a HealthKit method.
- [`HKErrorDomain`](../hkerrordomain.md) — The domain for all HealthKit errors.
