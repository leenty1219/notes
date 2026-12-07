---
title: "CMAuthorizationStatus"
path: /documentation/coremotion/cmauthorizationstatus
url: https://developer.apple.com/documentation/coremotion/cmauthorizationstatus
kind: enum
module: Core Motion
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 4.0+"
---

# CMAuthorizationStatus

*Enumeration*

The authorization status for motion-related features.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 4.0+

```swift
enum CMAuthorizationStatus
```

## Topics

### Enumeration Cases

- [`CMAuthorizationStatus.notDetermined`](cmauthorizationstatus/notdetermined.md) — The status has not yet been determined.
- [`CMAuthorizationStatus.restricted`](cmauthorizationstatus/restricted.md) — Access is denied due to system-wide restrictions.
- [`CMAuthorizationStatus.denied`](cmauthorizationstatus/denied.md) — Access was denied by the user.
- [`CMAuthorizationStatus.authorized`](cmauthorizationstatus/authorized.md) — Access was granted by the user.

### Initializers

- [`init(rawValue:)`](cmauthorizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Determining Altitude Availability

- [`isAbsoluteAltitudeAvailable()`](cmaltimeter/isabsolutealtitudeavailable().md) — Returns a Boolean value indicating whether the current device reports changes in the absolute altitude.
- [`isRelativeAltitudeAvailable()`](cmaltimeter/isrelativealtitudeavailable().md) — Returns a Boolean value indicating whether the current device supports generating data for relative altitude changes.
- [`authorizationStatus()`](cmaltimeter/authorizationstatus().md) — Returns a value indicating whether the app is authorized to retrieve altimeter data.
