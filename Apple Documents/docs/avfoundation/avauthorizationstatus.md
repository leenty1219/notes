---
title: "AVAuthorizationStatus"
path: /documentation/avfoundation/avauthorizationstatus
url: https://developer.apple.com/documentation/avfoundation/avauthorizationstatus
kind: enum
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+"
---

# AVAuthorizationStatus

*Enumeration*

Constants that indicate the status of an app’s authorization to capture media.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 17.0+, visionOS 1.0+

```swift
enum AVAuthorizationStatus
```

## Overview

Call [`authorizationStatus(for:)`](avcapturedevice/authorizationstatus(for_)~3243b9.md) to determine the app’s current permission to capture media.

## Topics

### Status values

- [`AVAuthorizationStatus.notDetermined`](avauthorizationstatus/notdetermined.md) — A status that indicates the user hasn’t yet granted or denied authorization.
- [`AVAuthorizationStatus.restricted`](avauthorizationstatus/restricted.md) — A status that indicates the app isn’t permitted to use media capture devices.
- [`AVAuthorizationStatus.denied`](avauthorizationstatus/denied.md) — A status that indicates the user has explicitly denied an app permission to capture media.
- [`AVAuthorizationStatus.authorized`](avauthorizationstatus/authorized.md) — A status that indicates the user has explicitly granted an app permission to capture media.

### Initializers

- [`init(rawValue:)`](avauthorizationstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authorizing device access

- [`requestAccess(for:completionHandler:)`](avcapturedevice/requestaccess(for_completionhandler_)~2c72ca.md) — Requests the user’s permission to allow the app to capture media of a particular type.
- [`authorizationStatus(for:)`](avcapturedevice/authorizationstatus(for_)~3243b9.md) — Returns an authorization status that indicates whether the user grants the app permission to capture media of a particular type.
