---
title: "status(forApplicationPermission:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/status(forapplicationpermission:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/status(forapplicationpermission:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# status(forApplicationPermission:completionHandler:)

*Instance Method*

Determines the authorization status of the specified permission.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
func status(forApplicationPermission applicationPermission: CKContainer.ApplicationPermissions, completionHandler: @escaping @Sendable (CKContainer.ApplicationPermissionStatus, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func applicationPermissionStatus(for applicationPermission: CKContainer.ApplicationPermissions) async throws -> CKContainer.ApplicationPermissionStatus
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `applicationPermission`: The permission to check. For a list of possible values, see [`CKContainer.ApplicationPermissions`](applicationpermissions.md).
- `completionHandler`: The handler to execute with the outcome.

## Discussion

Use this method to determine the extra capabilities that the user grants to your app. If your app doesn’t have a specific permission, calling this method yields [`CKContainer.ApplicationPermissionStatus.initialState`](applicationpermissionstatus/initialstate.md). In response, call the [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) method to prompt the user to provide their permission.

## See Also

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`CKContainer.Application`](application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissions`](applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionBlock`](applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*
