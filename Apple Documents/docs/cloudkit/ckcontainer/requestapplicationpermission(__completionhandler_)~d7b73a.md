---
title: "requestApplicationPermission(_:completionHandler:)"
path: /documentation/cloudkit/ckcontainer/requestapplicationpermission(_:completionhandler:)
url: https://developer.apple.com/documentation/cloudkit/ckcontainer/requestapplicationpermission(_:completionhandler:)
kind: method
module: CloudKit
platforms: "iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)"
---

# requestApplicationPermission(_:completionHandler:)

*Instance Method*

Prompts the user to authorize the specified permission.

**Availability:** iOS 8.0+ (deprecated 17.0), iPadOS 8.0+ (deprecated 17.0), Mac Catalyst 13.1+ (deprecated 17.0), macOS 10.0+ (deprecated 14.0), tvOS 9.0+ (deprecated 17.0), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 10.0)

```swift
func requestApplicationPermission(_ applicationPermission: CKContainer.ApplicationPermissions, completionHandler: @escaping @Sendable (CKContainer.ApplicationPermissionStatus, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

```swift
func requestApplicationPermission(_ applicationPermission: CKContainer.ApplicationPermissions) async throws -> CKContainer.ApplicationPermissionStatus
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS*

## Parameters

- `applicationPermission`: The permission to request. This permission applies only to the current container. For a list of possible values, see [`CKContainer.ApplicationPermissions`](applicationpermissions.md).
- `completionHandler`: The handler to execute with the outcome.

## Discussion

To implement social features in your app, it’s possible to correlate a user record with the user’s actual name, but your app must get permission from the user to do so. Making a user record discoverable to the contacts of that user involves calling the [`requestApplicationPermission(_:completionHandler:)`](requestapplicationpermission(__completionhandler_)~d7b73a.md) method and asking for the [`userDiscoverability`](applicationpermissions/userdiscoverability.md) permission. When you call that method, CloudKit asks the user whether the user record can become discoverable. If the user grants the request, that user’s contacts can discover that user’s true identity when running the app. To discover the contacts of the current user, you use the `discoverAllContactUserInfos(completionHandler:)` method or one of several other methods to get the related user information.

The first time you request a permission on any of the user’s devices, the user receives a prompt to grant or deny the request. After the user grants or denies a permission, subsequent requests for the same permission (on the same or separate devices), don’t prompt the user again.

This method runs asynchronously, and the system calls your completion handler on an arbitrary queue and provides the outcome.

## See Also

### Requesting and Determining App Permissions

- [`status(forApplicationPermission:completionHandler:)`](status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.Application`](application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissions`](applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionBlock`](applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus`](applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*
