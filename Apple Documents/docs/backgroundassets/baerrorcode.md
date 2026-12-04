---
title: "BAErrorCode"
path: /documentation/backgroundassets/baerrorcode
url: https://developer.apple.com/documentation/backgroundassets/baerrorcode
kind: enum
module: Background Assets
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 18.4+, visionOS 2.4+"
---

# BAErrorCode

*Enumeration*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 18.4+, visionOS 2.4+

```swift
enum BAErrorCode
```

## Topics

### Error codes

- [`BAErrorCode.callFromExtensionNotAllowed`](baerrorcode/callfromextensionnotallowed.md)
- [`BAErrorCode.callFromInactiveProcessNotAllowed`](baerrorcode/callfrominactiveprocessnotallowed.md)
- [`BAErrorCode.callerConnectionInvalid`](baerrorcode/callerconnectioninvalid.md)
- [`BAErrorCode.callerConnectionNotAccepted`](baerrorcode/callerconnectionnotaccepted.md)
- [`BAErrorCode.downloadAlreadyFailed`](baerrorcode/downloadalreadyfailed.md)
- [`BAErrorCode.downloadAlreadyScheduled`](baerrorcode/downloadalreadyscheduled.md)
- [`BAErrorCode.downloadBackgroundActivityProhibited`](baerrorcode/downloadbackgroundactivityprohibited.md)
- [`BAErrorCode.downloadEssentialDownloadNotPermitted`](baerrorcode/downloadessentialdownloadnotpermitted.md)
- [`BAErrorCode.downloadFailedToStart`](baerrorcode/downloadfailedtostart.md)
- [`BAErrorCode.downloadInvalid`](baerrorcode/downloadinvalid.md)
- [`BAErrorCode.downloadNotScheduled`](baerrorcode/downloadnotscheduled.md)
- [`BAErrorCode.downloadWouldExceedAllowance`](baerrorcode/downloadwouldexceedallowance.md)
- [`BAErrorCode.sessionDownloadAllowanceExceeded`](baerrorcode/sessiondownloadallowanceexceeded.md)
- [`BAErrorCode.sessionDownloadDisallowedByAllowance`](baerrorcode/sessiondownloaddisallowedbyallowance.md)
- [`BAErrorCode.sessionDownloadDisallowedByDomain`](baerrorcode/sessiondownloaddisallowedbydomain.md)
- [`BAErrorCode.sessionDownloadNotPermittedBeforeAppLaunch`](baerrorcode/sessiondownloadnotpermittedbeforeapplaunch.md)

### Initializers

- [`init(rawValue:)`](baerrorcode/init(rawvalue_)~856649.md)

### Enumeration Cases

- [`BAErrorCode.downloadDoesNotExist`](baerrorcode/downloaddoesnotexist.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`ManagedBackgroundAssetsError`](managedbackgroundassetserror.md) — An error for a managed asset pack.
- [`BAErrorDomain`](baerrordomain.md)
- [`AssetPackManager.LocalAvailabilityError`](assetpackmanager/localavailabilityerror.md) — An error that provides information about local asset pack availability, distinguishing between successes and failures.
