---
title: "CKContainer.ApplicationPermissionBlock"
path: /documentation/cloudkit/ckcontainer/applicationpermissionblock
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/applicationpermissionblock
kind: typealias
module: CloudKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# CKContainer.ApplicationPermissionBlock

*Type Alias*

A closure that processes the outcome of a permissions request.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.10+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
typealias ApplicationPermissionBlock = (CKContainer.ApplicationPermissionStatus, (any Error)?) -> Void
```

## Discussion

When you request or determine the status of a permission, use this closure to process the result. The closure has no return value and takes the following parameters:

- The permission’s status. For a list of possible values, see [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md).
- An error if the system can’t fulfill the request, or `nil` if it successfully determines the status.

## See Also

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`status(forApplicationPermission:completionHandler:)`](status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.Application`](application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissions`](applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*
