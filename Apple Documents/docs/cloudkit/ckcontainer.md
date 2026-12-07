---
title: "CKContainer"
path: /documentation/cloudkit/ckcontainer
url: https://developer.apple.com/documentation/cloudkit/ckcontainer
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKContainer

*Class*

A conduit to your app’s databases.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKContainer
```

## Mentioned in

- [Designing and Creating a CloudKit Database](designing-and-creating-a-cloudkit-database.md)
- [Identifying an App’s Containers](identifying-an-app-s-containers.md)

## Overview

A container manages all explicit and implicit attempts to access its contents.

Every app has a default container that manages its own content. If you develop a suite of apps, you can access any containers that you have the appropriate entitlements for. Each new container distinguishes between public and private data. CloudKit always stores private data in the appropriate container directory in the user’s iCloud account.

> **Note**
>
> `CKContainer` instances operate with a [`QualityOfService.userInitiated`](../foundation/qualityofservice/userinitiated.md) quality of service level by default. For information about quality of service, see [Prioritize Work with Quality of Service Classes](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/EnergyGuide-iOS/PrioritizeWorkWithQoS.html#//apple_ref/doc/uid/TP40015243-CH39) in [Energy Efficiency Guide for iOS Apps](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/EnergyGuide-iOS/index.html#//apple_ref/doc/uid/TP40015243) and [Prioritize Work at the Task Level](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/PrioritizeWorkAtTheTaskLevel.html#//apple_ref/doc/uid/TP40013929-CH35) in [Energy Efficiency Guide for Mac Apps](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/index.html#//apple_ref/doc/uid/TP40013929).

### Interacting with a Container

A container coordinates all interactions between your app and the server. Most of these interactions involve the following tasks:

- Determining whether the user has an iCloud account, which lets you know if you can write data to the user’s personal storage.
- With the user’s permission, discovering other users who the current user knows, and making the current user’s information discoverable.
- Getting the container or one of its databases to use with an operation.

### Public and Private Databases

Each container provides a public and a private database for storing data. The contents of the public database are accessible to all users of the app, whereas the contents of the private database are, by default, visible only to the current user. Content that is specific to a single user usually belongs in that user’s private database, whereas app-related content that you provide (or that users want to share) belongs in the public database.

The public database is always available, regardless of whether the device has an active iCloud account. When there isn’t an iCloud account, your app can fetch records from and query the public database, but it can’t save changes. Saving records to the public database requires an active iCloud account to identify the owner of those records. Access to the private database always requires an active iCloud account on the device.

> **Note**
>
> The data in a public database counts toward the iCloud storage quota of the app that owns the container. That data doesn’t count toward the storage quota of any single user. Data in the private database counts toward the user’s iCloud storage quota.

### Using iCloud

Whenever possible, design your app to run gracefully with or without an active iCloud account. Even without an active iCloud account, apps can fetch records from the public database and display that information to the user. If your app requires the ability to write to the public database or requires access to the private database, notify the user of the reason and encourage them to enable iCloud. You can even provide a button that takes the user directly to Settings so that they can enable iCloud. To implement such a button, have the button’s action open the URL that the [`openSettingsURLString`](../uikit/uiapplication/opensettingsurlstring.md) constant provides.

### User Records and Permissions

When a user accesses a container for the first time, CloudKit assigns them a unique identifier and uses it to create two user records — one in the app’s public database and another in that user’s private database. By default, these records don’t contain any identifying personal information, but you can use the record in the user’s private database to store additional, nonsensitive information about that user. Because the public database’s user record is accessible to all users of your app, don’t use it to store information about the user.

While a user record isn’t the same as the user’s [`CKUserIdentity`](ckuseridentity.md), the identity does provide the identifier of their user record that you can use to fetch that record from either the public database or the user’s private database. For more information, see [`userRecordID`](ckuseridentity/userrecordid.md).

### Testing Your Code Using the Development Container

At runtime, CloudKit uses your app’s `com.apple.developer.icloud-container-environment` entitlement to discover whether you’re using a `Development` or `Production` version of your provisioning profile. When you configure the entitlement for development, CloudKit configures the app’s containers to use the development server. The development environment is a safe place to make changes during the development process without disrupting users of your app. You can add new fields to records programmatically, and you can delete or modify fields using iCloud Dashboard.

Before shipping your app, always test your app’s behavior in the production environment. The production server generates errors when your app tries to add record types or add new fields to existing record types. Testing in the production environment helps you find and fix the places in your code where you’re making those types of changes. You can use CloudKit Dashboard to modify record types in the development environment, and then migrate those changes to the production environment.

> **Note**
>
> Simulator works only with the development environment. When you’re ready to test your app in a production environment, do so from a device.

## Topics

### Creating Containers

- [`default()`](ckcontainer/default().md) — Returns the app’s default container.
- [`init(identifier:)`](ckcontainer/init(identifier_)~f2299b.md) — Creates a container for the specified identifier.

### Getting the Public and Private Databases

- [`privateCloudDatabase`](ckcontainer/privateclouddatabase.md) — The user’s private database.
- [`publicCloudDatabase`](ckcontainer/publicclouddatabase.md) — The app’s public database.
- [`sharedCloudDatabase`](ckcontainer/sharedclouddatabase.md) — The database that contains shared data.
- [`database(with:)`](ckcontainer/database(with_)~79d435.md) — Returns the database with the specified scope.

### Getting the Container’s Identifier

- [`containerIdentifier`](ckcontainer/containeridentifier.md) — The container’s unique identifier.

### Determining the User’s iCloud Access Status

- [`accountStatus(completionHandler:)`](ckcontainer/accountstatus(completionhandler_)~f56752.md) — Determines whether the system can access the user’s iCloud account.
- [`CKAccountStatus`](ckaccountstatus.md) — Constants that indicate the availability of the user’s iCloud account.

### Requesting and Determining App Permissions

- [`requestApplicationPermission(_:completionHandler:)`](ckcontainer/requestapplicationpermission(__completionhandler_)~d7b73a.md) — Prompts the user to authorize the specified permission. *(deprecated)*
- [`status(forApplicationPermission:completionHandler:)`](ckcontainer/status(forapplicationpermission_completionhandler_)~4011ce.md) — Determines the authorization status of the specified permission. *(deprecated)*
- [`CKContainer.Application`](ckcontainer/application.md) — A collection of types for app permissions.
- [`CKContainer.ApplicationPermissions`](ckcontainer/applicationpermissions.md) — Constants that represent the permissions that a user grants.
- [`CKContainer.ApplicationPermissionBlock`](ckcontainer/applicationpermissionblock.md) — A closure that processes the outcome of a permissions request. *(deprecated)*
- [`CKContainer.ApplicationPermissionStatus`](ckcontainer/applicationpermissionstatus.md) — Constants that represent the status of a permission. *(deprecated)*

### Performing Operations on the Container

- [`add(_:)`](ckcontainer/add(__)~29d7c7.md) — Adds an operation to the container’s queue.

### Discovering User Records

- [`discoverAllIdentities(completionHandler:)`](ckcontainer/discoverallidentities(completionhandler_)~18dd0e.md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`discoverUserIdentity(withEmailAddress:completionHandler:)`](ckcontainer/discoveruseridentity(withemailaddress_completionhandler_)~9bbf54.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`discoverUserIdentity(withPhoneNumber:completionHandler:)`](ckcontainer/discoveruseridentity(withphonenumber_completionhandler_)~74ce77.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`discoverUserIdentity(withUserRecordID:completionHandler:)`](ckcontainer/discoveruseridentity(withuserrecordid_completionhandler_)~c8c040.md) — Fetches the user identity for the specified user record ID. *(deprecated)*
- [`fetchShareParticipant(withEmailAddress:completionHandler:)`](ckcontainer/fetchshareparticipant(withemailaddress_completionhandler_)~7e910b.md) — Fetches the share participant with the specified email address.
- [`fetchShareParticipant(withPhoneNumber:completionHandler:)`](ckcontainer/fetchshareparticipant(withphonenumber_completionhandler_)~cdd892.md) — Fetches the share participant with the specified phone number.
- [`fetchShareParticipant(withUserRecordID:completionHandler:)`](ckcontainer/fetchshareparticipant(withuserrecordid_completionhandler_)~e2d65f.md) — Fetches the share participant with the specified user record ID.
- [`fetchUserRecordID(completionHandler:)`](ckcontainer/fetchuserrecordid(completionhandler_)~3a94ed.md) — Fetches the user record ID of the current user.
- [`CKCurrentUserDefaultName`](ckcurrentuserdefaultname.md) — A constant that provides the current user’s default name.
- [`CKOwnerDefaultName`](ckownerdefaultname.md) — A constant that provides the default owner’s name. *(deprecated)*

### Fetching Long-Lived Operations

- [`fetchAllLongLivedOperationIDs(completionHandler:)`](ckcontainer/fetchalllonglivedoperationids(completionhandler_)~a1fb8d.md) — Fetches the IDs of any long-lived operations that are running.
- [`fetchLongLivedOperation(withID:completionHandler:)`](ckcontainer/fetchlonglivedoperation(withid_completionhandler_)~c7d0ac.md) — Fetches the long-lived operation for the specified operation ID.

### Accessing Container Metadata

- [`fetchShareMetadata(with:completionHandler:)`](ckcontainer/fetchsharemetadata(with_completionhandler_)~18c886.md) — Fetches the share metadata for the specified share URL.
- [`accept(_:completionHandler:)`](ckcontainer/accept(__completionhandler_)-949ea~d8dceb.md) — Accepts the specified share metadata.
- [`CKAccountChanged`](../foundation/nsnotification/name-swift.struct/ckaccountchanged.md) — A notification that a container posts when the status of an iCloud account changes.

### Instance Methods

- [`accept(_:)`](ckcontainer/accept(__)-5vv8p~204e18.md) — Accepts the specified share metadata and returns the accepted share to an awaiting caller.
- [`accept(_:)`](ckcontainer/accept(__)-t0ny~e0967b.md) — Accepts the specified share metadatas and returns the accepted shares to an awaiting caller.
- [`accept(_:completionHandler:)`](ckcontainer/accept(__completionhandler_)-7s3t7~373a74.md) — Accepts the specified share metadatas.
- [`allLongLivedOperationIDs()`](ckcontainer/alllonglivedoperationids().md) — Fetches the IDs of any long-lived operations that are running and returns them to an awaiting caller.
- [`allUserIdentitiesFromContacts()`](ckcontainer/alluseridentitiesfromcontacts().md) — Fetches all user identities that match entries in the user’s Contacts. *(deprecated)*
- [`configuredWith(configuration:group:body:)`](ckcontainer/configuredwith(configuration_group_body_)-40x6k~800269.md) — Applies a temporary configuration to the container within the scope of a closure.
- [`configuredWith(configuration:group:body:)`](ckcontainer/configuredwith(configuration_group_body_)-4kc2l~8e0f17.md) — Applies a temporary configuration to the container within the scope of a closure that supports concurrency.
- [`discoverUserIdentities(forEmailAddresses:completionHandler:)`](ckcontainer/discoveruseridentities(foremailaddresses_completionhandler_)~a4c612.md) — Fetches the user identities for the specified email addresses. *(deprecated)*
- [`discoverUserIdentities(forPhoneNumbers:completionHandler:)`](ckcontainer/discoveruseridentities(forphonenumbers_completionhandler_)~67eeac.md) — Fetches the user identities for the specified phone numbers. *(deprecated)*
- [`discoverUserIdentities(forUserRecordIDs:completionHandler:)`](ckcontainer/discoveruseridentities(foruserrecordids_completionhandler_)~82e64a.md) — Fetches the user identities for the specified user record IDs. *(deprecated)*
- [`fetchShareMetadatas(for:completionHandler:)`](ckcontainer/fetchsharemetadatas(for_completionhandler_)~501683.md) — Fetches share metadatas for the specified share URLs.
- [`fetchShareParticipants(forEmailAddresses:completionHandler:)`](ckcontainer/fetchshareparticipants(foremailaddresses_completionhandler_)~098eab.md) — Fetches share participants with the specified email addresses.
- [`fetchShareParticipants(forPhoneNumbers:completionHandler:)`](ckcontainer/fetchshareparticipants(forphonenumbers_completionhandler_)~2b5300.md) — Fetches share participants with the specified phone numbers.
- [`fetchShareParticipants(forUserRecordIDs:completionHandler:)`](ckcontainer/fetchshareparticipants(foruserrecordids_completionhandler_)~85176d.md) — Fetches share participants with the specified user record IDs.
- [`longLivedOperation(for:)`](ckcontainer/longlivedoperation(for_)~35cf0f.md) — Fetches the long-lived operation for the specified operation ID and returns it to an awaiting caller.
- [`requestShareAccess(for:)`](ckcontainer/requestshareaccess(for_)~32636a.md) — Requests access to the specified share URLs, and returns the results to an awaiting caller.
- [`shareMetadata(for:)`](ckcontainer/sharemetadata(for_)~4f677c.md) — Fetches the share metadata for the specified share URL.
- [`shareMetadatas(for:)`](ckcontainer/sharemetadatas(for_)~feb24e.md) — Fetches share metadatas for the specified share URLs and returns them to an awaiting caller.
- [`shareParticipant(forEmailAddress:)`](ckcontainer/shareparticipant(foremailaddress_)~98a531.md) — Fetches the share participant with the specified email address.
- [`shareParticipant(forPhoneNumber:)`](ckcontainer/shareparticipant(forphonenumber_)~aabca0.md) — Fetches the share participant with the specified phone number.
- [`shareParticipant(forUserRecordID:)`](ckcontainer/shareparticipant(foruserrecordid_)~44a920.md) — Fetches the share participant with the specified user record ID.
- [`shareParticipants(for:)`](ckcontainer/shareparticipants(for_)~dabb0f.md) — Fetches share participants with the specified lookup infos and returns them to an awaiting caller.
- [`shareParticipants(forEmailAddresses:)`](ckcontainer/shareparticipants(foremailaddresses_)~965c2f.md) — Fetches share participants with the specified email addresses and returns them to an awaiting caller.
- [`shareParticipants(forPhoneNumbers:)`](ckcontainer/shareparticipants(forphonenumbers_)~896e9c.md) — Fetches share participants with the specified phone numbers and returns them to an awaiting caller.
- [`shareParticipants(forUserRecordIDs:)`](ckcontainer/shareparticipants(foruserrecordids_)~acb8b8.md) — Fetches share participants with the specified user record IDs and returns them to an awaiting caller.
- [`userIdentities(forEmailAddresses:)`](ckcontainer/useridentities(foremailaddresses_)~69fccc.md) — Fetches the user identities for the specified email addresses and returns them to an awaiting caller. *(deprecated)*
- [`userIdentities(forPhoneNumbers:)`](ckcontainer/useridentities(forphonenumbers_)~cd932d.md) — Fetches the user identities for the specified phone numbers and returns them to an awaiting caller. *(deprecated)*
- [`userIdentities(forUserRecordIDs:)`](ckcontainer/useridentities(foruserrecordids_)~078a34.md) — Fetches the user identities for the specified user record IDs and returns them to an awaiting caller. *(deprecated)*
- [`userIdentity(forEmailAddress:)`](ckcontainer/useridentity(foremailaddress_)~004c91.md) — Fetches the user identity for the specified email address. *(deprecated)*
- [`userIdentity(forPhoneNumber:)`](ckcontainer/useridentity(forphonenumber_)~61fbe9.md) — Fetches the user identity for the specified phone number. *(deprecated)*
- [`userIdentity(forUserRecordID:)`](ckcontainer/useridentity(foruserrecordid_)~037192.md) — Fetches the user identity for the specified user record ID. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Core objects

- [`CKDatabase`](ckdatabase.md) — An object that represents a collection of record zones and subscriptions.
- [`CKOperationGroup`](ckoperationgroup.md) — An explicit association between two or more operations.
