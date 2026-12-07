---
title: "CKContainer.ApplicationPermissionStatus"
path: /documentation/cloudkit/ckcontainer/applicationpermissionstatus
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/applicationpermissionstatus
kind: enum
module: CloudKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# CKContainer.ApplicationPermissionStatus

*Enumeration*

Constants that represent the status of a permission.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
enum ApplicationPermissionStatus
```

## Topics

### Permission Statuses

- [`CKContainer.ApplicationPermissionStatus.initialState`](applicationpermissionstatus/initialstate.md) — The app is yet to request the permission. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus.couldNotComplete`](applicationpermissionstatus/couldnotcomplete.md) — An error that occurs while processing the permission request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus.denied`](applicationpermissionstatus/denied.md) — The user denies the permission. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus.granted`](applicationpermissionstatus/granted.md) — The user grants the permission. *(deprecated)*

### Initializers

- [`init(rawValue:)`](applicationpermissionstatus/init(rawvalue_)~856649.md) *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`status(forApplicationPermission:completionHandler:)`](status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.Application`](application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissions`](applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionBlock`](applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
