---
title: "CKContainer.ApplicationPermissions"
path: /documentation/cloudkit/ckcontainer/applicationpermissions
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/applicationpermissions
kind: struct
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKContainer.ApplicationPermissions

*Structure*

Constants that represent the permissions that a user grants.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
struct ApplicationPermissions
```

## Topics

### Creating Permissions

- [`init(rawValue:)`](applicationpermissions/init(rawvalue_)~856649.md) — Creates a premission with the specified raw value.

### Accessing Permissions

- [`userDiscoverability`](applicationpermissions/userdiscoverability.md) — The user is discoverable using their email address. *(deprecated)*

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`status(forApplicationPermission:completionHandler:)`](status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.Application`](application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissionBlock`](applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*
