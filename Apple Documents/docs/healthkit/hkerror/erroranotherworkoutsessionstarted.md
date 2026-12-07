---
title: "errorAnotherWorkoutSessionStarted"
path: /documentation/healthkit/hkerror/erroranotherworkoutsessionstarted
url: https://developer.apple.com/documentation/healthkit/hkerror/erroranotherworkoutsessionstarted
kind: property
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# errorAnotherWorkoutSessionStarted

*Type Property*

Another app started a workout session.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var errorAnotherWorkoutSessionStarted: HKError.Code { get }
```

## Discussion

This error occurs whenever a second workout session is started. Apple Watch only runs one workout session at a time. If the user begins a second workout session in a different app, the original session receives this error message and then ends. The second session then starts.

## See Also

### Accessing errors

- [`HKError.Code`](code.md) — Error codes returned by HealthKit.
- [`noError`](noerror.md) — No error occurred.
- [`errorHealthDataUnavailable`](errorhealthdataunavailable.md) — The user accessed HealthKit on an unsupported device.
- [`errorHealthDataRestricted`](errorhealthdatarestricted.md) — A Mobile Device Management (MDM) profile restricts the use of HealthKit on this device.
- [`errorInvalidArgument`](errorinvalidargument.md) — The app passed an invalid argument to the HealthKit API.
- [`errorAuthorizationDenied`](errorauthorizationdenied.md) — The user hasn’t given the app permission to save data.
- [`errorAuthorizationNotDetermined`](errorauthorizationnotdetermined.md) — The app hasn’t yet asked the user for the authorization required to complete the task.
- [`errorRequiredAuthorizationDenied`](errorrequiredauthorizationdenied.md) — The user hasn’t granted the application authorization to access all the required clinical record types.
- [`errorDatabaseInaccessible`](errordatabaseinaccessible.md) — The HealthKit data is unavailable because it’s protected and the device is locked.
- [`errorUserCanceled`](errorusercanceled.md) — The user canceled the operation.
- [`errorUserExitedWorkoutSession`](erroruserexitedworkoutsession.md) — The user exited your application while a workout session was running.
- [`errorNoData`](errornodata.md) — Data is unavailable for the requested query and predicate.
