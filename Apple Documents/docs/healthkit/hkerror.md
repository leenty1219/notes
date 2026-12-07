---
title: "HKError"
path: /documentation/healthkit/hkerror
url: https://developer.apple.com/documentation/healthkit/hkerror
kind: struct
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# HKError

*Structure*

An error returned from a HealthKit method.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct HKError
```

## Topics

### Accessing errors

- [`HKError.Code`](hkerror/code.md) — Error codes returned by HealthKit.
- [`noError`](hkerror/noerror.md) — No error occurred.
- [`errorHealthDataUnavailable`](hkerror/errorhealthdataunavailable.md) — The user accessed HealthKit on an unsupported device.
- [`errorHealthDataRestricted`](hkerror/errorhealthdatarestricted.md) — A Mobile Device Management (MDM) profile restricts the use of HealthKit on this device.
- [`errorInvalidArgument`](hkerror/errorinvalidargument.md) — The app passed an invalid argument to the HealthKit API.
- [`errorAuthorizationDenied`](hkerror/errorauthorizationdenied.md) — The user hasn’t given the app permission to save data.
- [`errorAuthorizationNotDetermined`](hkerror/errorauthorizationnotdetermined.md) — The app hasn’t yet asked the user for the authorization required to complete the task.
- [`errorRequiredAuthorizationDenied`](hkerror/errorrequiredauthorizationdenied.md) — The user hasn’t granted the application authorization to access all the required clinical record types.
- [`errorDatabaseInaccessible`](hkerror/errordatabaseinaccessible.md) — The HealthKit data is unavailable because it’s protected and the device is locked.
- [`errorUserCanceled`](hkerror/errorusercanceled.md) — The user canceled the operation.
- [`errorAnotherWorkoutSessionStarted`](hkerror/erroranotherworkoutsessionstarted.md) — Another app started a workout session.
- [`errorUserExitedWorkoutSession`](hkerror/erroruserexitedworkoutsession.md) — The user exited your application while a workout session was running.
- [`errorNoData`](hkerror/errornodata.md) — Data is unavailable for the requested query and predicate.

### Type Properties

- [`errorBackgroundWorkoutSessionNotAllowed`](hkerror/errorbackgroundworkoutsessionnotallowed.md)
- [`errorDataSizeExceeded`](hkerror/errordatasizeexceeded.md)
- [`errorDomain`](hkerror/errordomain.md)
- [`errorNotPermissibleForGuestUserMode`](hkerror/errornotpermissibleforguestusermode.md) — The app attempted to write HealthKit data while in a Guest User session in visionOS.
- [`errorWorkoutActivityNotAllowed`](hkerror/errorworkoutactivitynotallowed.md)
- [`unknownError`](hkerror/unknownerror.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`HKErrorDomain`](hkerrordomain.md) — The domain for all HealthKit errors.
- [`HKError.Code`](hkerror/code.md) — Error codes returned by HealthKit.
