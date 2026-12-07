---
title: "CKContainer.Application"
path: /documentation/cloudkit/ckcontainer/application
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/application
kind: enum
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+"
---

# CKContainer.Application

*Enumeration*

A collection of types for app permissions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS, watchOS 3.0+, Swift 4.2+

```swift
enum Application
```

## Topics

### Container Application Types

- [`CKContainer.Application.Permissions`](application/permissions.md) — A type that represents the permissions that a user grants.
- [`CKContainer.Application.PermissionBlock`](application/permissionblock.md) — A type that represents a handler that processes the outcome of a permission’s request.
- [`CKContainer.Application.PermissionStatus`](application/permissionstatus.md) — A type that represents the status of a permission.

## See Also

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`status(forApplicationPermission:completionHandler:)`](status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.ApplicationPermissions`](applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionBlock`](applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*
