---
title: "CKSyncEngine"
path: /documentation/cloudkit/cksyncengine-5sie5
url: https://developer.apple.com/documentation/cloudkit/cksyncengine-5sie5
kind: class
module: CloudKit
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+"
---

# CKSyncEngine

*Class*

An object that manages the synchronization of local and remote record data.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS, watchOS 10.0+

```swift
final class CKSyncEngine
```

## Mentioned in

- [Deciding whether CloudKit is right for your app](deciding-whether-cloudkit-is-right-for-your-app.md)

## Overview

Use [`CKSyncEngine`](cksyncengine-5sie5.md) to handle your app’s CloudKit sync operations and benefit from the performance and reliability it provides. To use the class, create an instance early in your app’s launch process and specify a database to sync. Thereafter, and depending on good system conditions, the sync engine periodically pushes and pulls database and record zone changes on the app’s behalf. To participate in those sync operations and to provide the engine with the changes to send, create a type that conforms to [`CKSyncEngineDelegate`](cksyncenginedelegate-1q7g8.md) and assign an instance of it to the engine’s configuration. You can have multiple instances of [`CKSyncEngine`](cksyncengine-5sie5.md) in a single process, each targeting a different database. For example, you may have one syncing a person’s private database and another syncing their shared database.

Because periodic sync relies on good system conditions — adequate battery charge, an active network connection, a signed-in iCloud account, and so on — the engine’s sync schedule is indeterminate. If you need to sync immediately, like when your app requires it has the most recent changes before continuing, use the [`fetchChanges(_:)`](cksyncengine-5sie5/fetchchanges(__)~bc46f3.md) and [`sendChanges(_:)`](cksyncengine-5sie5/sendchanges(__)~bacb21.md) methods.

The sync engine uses an opaque type to track its internal state, and it’s your responsibility to persist that state to disk and make it available across app launches so the engine can function properly. For more information, see [`handleEvent(_:syncEngine:)`](cksyncenginedelegate-1q7g8/handleevent(__syncengine_)~655859.md) and [`CKSyncEngine.Event.StateUpdate`](cksyncengine-5sie5/event/stateupdate.md).

[`CKSyncEngine`](cksyncengine-5sie5.md) requires the CloudKit and Remote notifications entitlements. For more information, see [Configuring iCloud services](../xcode/configuring-icloud-services.md) and [Configuring background execution modes](../xcode/configuring-background-execution-modes.md).

> **Important**
>
> Don’t use [`CKSyncEngine`](cksyncengine-5sie5.md) to sync your app’s public database.

### Send changes to iCloud

A sync engine requires you to tell it about any changes to send, which you do by invoking the [`add(pendingDatabaseChanges:)`](cksyncengine-5sie5/state-swift.class/add(pendingdatabasechanges_)~ba8ecd.md) and [`add(pendingRecordZoneChanges:)`](cksyncengine-5sie5/state-swift.class/add(pendingrecordzonechanges_)~a7498f.md) methods on the engine’s [`state`](cksyncengine-5sie5/state-swift.property.md) property. If there are no scheduled sync operations when you invoke these methods, the engine automatically schedules one. Database changes don’t require any additional input, but the sync engine does expect you to provide the individual record zone changes — in batches — and return them from your delegate’s implementation of [`nextRecordZoneChangeBatch(_:syncEngine:)`](cksyncenginedelegate-1q7g8/nextrecordzonechangebatch(__syncengine_)~acfac5.md). After the engine sends the changes, it notifies your delegate about their success (or failure) by dispatching [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](cksyncengine-5sie5/event/sentdatabasechanges(__)~ef1e8b.md) and [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](cksyncengine-5sie5/event/sentrecordzonechanges(__)~b7e09f.md) events.

### Batches

The sync engine sends record zone changes to the server in batches, where each batch corresponds to a single network request. After your app registers pending changes through [`add(pendingRecordZoneChanges:)`](cksyncengine-5sie5/state-swift.class/add(pendingrecordzonechanges_)~a7498f.md), the engine drives a send operation by repeatedly invoking [`nextRecordZoneChangeBatch(_:syncEngine:)`](cksyncenginedelegate-1q7g8/nextrecordzonechangebatch(__syncengine_)~acfac5.md) to gather those changes into batches and sending each batch as one request. It keeps asking for batches until your delegate returns `nil` or the operation is cancelled, meaning a single send operation may span many batches.

Each batch is bounded by the server’s per-request limit of 250 records (saves plus deletes combined); a batch that exceeds the limit fails with [`CKError.Code.limitExceeded`](ckerror/code/limitexceeded.md) and the sync engine treats it like any other send failure. To stay within the limit automatically, build your batches with [`init(pendingChanges:recordProvider:)`](cksyncengine-5sie5/recordzonechangebatch/init(pendingchanges_recordprovider_)~c9cbfa.md), which walks your pending changes in order and stops once the batch is full. Any changes that don’t fit stay in [`pendingRecordZoneChanges`](cksyncengine-5sie5/state-swift.class/pendingrecordzonechanges.md), so the engine picks them up on the next call.

After each batch finishes, the engine dispatches a [`CKSyncEngine.Event.sentRecordZoneChanges(_:)`](cksyncengine-5sie5/event/sentrecordzonechanges(__)~b7e09f.md) (or [`CKSyncEngine.Event.sentDatabaseChanges(_:)`](cksyncengine-5sie5/event/sentdatabasechanges(__)~ef1e8b.md), for database changes) event that describes only the records in that batch, so a single send operation produces one sent-changes event per batch rather than a single event for the whole operation.

When your delegate builds a batch, include only changes that fall within the scope specified by [`options`](cksyncengine-5sie5/sendchangescontext/options.md) on the provided context. Returning changes outside that scope causes the send to fail with [`invalidArguments`](ckerror/invalidarguments.md).

### Fetch changes from iCloud

By default, a sync engine attempts to discover an existing [`CKDatabaseSubscription`](ckdatabasesubscription.md) for the associated database and uses that to receive silent notifications about remote record changes. If the engine doesn’t find a subscription, it automatically creates one to use. On receipt of a notification, the engine schedules a sync operation to fetch the related changes. When that operation runs, the engine dispatches a [`CKSyncEngine.Event.willFetchChanges(_:)`](cksyncengine-5sie5/event/willfetchchanges(__)~1c5e87.md) event to your delegate. As it receives fetched changes, the engine dispatches [`CKSyncEngine.Event.fetchedDatabaseChanges(_:)`](cksyncengine-5sie5/event/fetcheddatabasechanges(__)~f4fde7.md) and [`CKSyncEngine.Event.fetchedRecordZoneChanges(_:)`](cksyncengine-5sie5/event/fetchedrecordzonechanges(__)~74ee7f.md), accordingly. After the operation finishes, the sync engine notifies your delegate by dispatching a [`CKSyncEngine.Event.didFetchChanges(_:)`](cksyncengine-5sie5/event/didfetchchanges(__)~b9be00.md) event. You handle all dispatched events in your delegate’s implementation of [`handleEvent(_:syncEngine:)`](cksyncenginedelegate-1q7g8/handleevent(__syncengine_)~655859.md).

### Sync Scheduling

#### Automatic sync

By default, the sync engine automatically schedules sync tasks on your behalf. If the user is signed in, the device has a network connection, and the system is generally in a good state, these scheduled syncs happen relatively quickly. However, if the device has no network, is low on power, or is otherwise under a heavy load, these automatic syncs might be delayed. Similarly, if the user isn’t signed in to an account, the sync engine won’t perform any sync tasks at all.

#### Manual sync

There may be some cases where you want to manually trigger a sync. For example, if you have a pull-to-refresh UI, you can call [`fetchChanges(_:)`](cksyncengine-5sie5/fetchchanges(__)~bc46f3.md) to tell the sync engine to fetch immediately. Or, if you have a “backup now” UI, you can call [`sendChanges(_:)`](cksyncengine-5sie5/sendchanges(__)~bacb21.md) to send to the server immediately.

### Error Handling

There are some transient errors that the sync engine handles automatically behind the scenes. The sync engine retries the operations for these transient errors automatically when it makes sense to do so. Specifically, the sync engine will handle the following errors on your behalf:

- [`CKError.Code.notAuthenticated`](ckerror/code/notauthenticated.md)
- [`CKError.Code.accountTemporarilyUnavailable`](ckerror/code/accounttemporarilyunavailable.md)
- [`CKError.Code.networkFailure`](ckerror/code/networkfailure.md)
- [`CKError.Code.networkUnavailable`](ckerror/code/networkunavailable.md)
- [`CKError.Code.requestRateLimited`](ckerror/code/requestratelimited.md)
- [`CKError.Code.serviceUnavailable`](ckerror/code/serviceunavailable.md)
- [`CKError.Code.zoneBusy`](ckerror/code/zonebusy.md)

When the sync engine encounters one of these errors, it waits for the system to be in a good state, and tries again. For example, if the server sends back a [`CKError.Code.requestRateLimited`](ckerror/code/requestratelimited.md) error, the sync engine respects this throttle and tries again after the error’s retry-after time.

`CKSyncEngine` does *not* handle errors that require application-specific logic. For example, if you try to save a record and get a [`CKError.Code.serverRecordChanged`](ckerror/code/serverrecordchanged.md), you need to handle that error yourself. There are plenty of errors that the sync engine cannot handle on your behalf, see [`CKError`](ckerror.md) for a list of all the possible errors.

### Accounts

`CKSyncEngine` monitors for account status, and it only syncs if there’s an account signed in. Because of this, you can initialize your `CKSyncEngine` at any time, regardless of account status. If there is no account, or if the user disabled sync in settings, the sync engine stays dormant in the background. Once an account is available, the sync engine starts syncing automatically.

The sync engine listens for when the user signs in or out of their account. When it notices an account change, it sends an [`CKSyncEngine.Event.accountChange(_:)`](cksyncengine-5sie5/event/accountchange(__)~ab7a53.md) to your delegate. It’s your responsibility to react appropriately to this change and update your local persistence.

> **Tip**
>
> A sample code project for [`CKSyncEngine`](cksyncengine-5sie5.md) is available on GitHub here: [CloudKit Samples: CKSyncEngine](https://github.com/apple/sample-cloudkit-sync-engine).

## Topics

### Creating a sync engine

- [`init(_:)`](cksyncengine-5sie5/init(__)~00a2b9.md) — Creates a sync engine with the specified configuration.
- [`CKSyncEngine.Configuration`](cksyncengine-5sie5/configuration.md) — A type that configures the attributes and behavior of a sync engine.

### Accessing the engine’s attributes

- [`database`](cksyncengine-5sie5/database.md) — The associated database.
- [`state`](cksyncengine-5sie5/state-swift.property.md) — A collection of state properties used to efficiently manage sync engine operation.
- [`CKSyncEngine.State`](cksyncengine-5sie5/state-swift.class.md) — An object that manages the sync engine’s state.

### Participating in scheduled sync operations

- [`CKSyncEngineDelegate`](cksyncenginedelegate-1q7g8.md) — An interface for providing record data to a sync engine and customizing that engine’s behavior.

### Invoking manual sync operations

- [`fetchChanges(_:)`](cksyncengine-5sie5/fetchchanges(__)~bc46f3.md) — Fetches pending remote changes from the server.
- [`CKSyncEngine.FetchChangesOptions`](cksyncengine-5sie5/fetchchangesoptions.md) — A set of options to use when fetching changes from the server.
- [`sendChanges(_:)`](cksyncengine-5sie5/sendchanges(__)~bacb21.md) — Sends pending local changes to the server.
- [`CKSyncEngine.SendChangesOptions`](cksyncengine-5sie5/sendchangesoptions.md) — A set of options to use when sending changes to the server.

### Canceling operations

- [`cancelOperations()`](cksyncengine-5sie5/canceloperations().md) — Cancels any in-progress or pending sync operations.

### Debugging the sync engine

- [`description`](cksyncengine-5sie5/description.md) — The textual description of the engine that’s suitable for logging.

### Structures

- [`CKSyncEngine.FetchChangesContext`](cksyncengine-5sie5/fetchchangescontext.md) — The context of an attempt to fetch changes from the server.
- [`CKSyncEngine.RecordZoneChangeBatch`](cksyncengine-5sie5/recordzonechangebatch.md) — A type that contains the record changes for a single send operation.
- [`CKSyncEngine.SendChangesContext`](cksyncengine-5sie5/sendchangescontext.md) — The context of an attempt to send changes to the server.

### Enumerations

- [`CKSyncEngine.Event`](cksyncengine-5sie5/event.md) — Describes an event that occurs during a sync operation.
- [`CKSyncEngine.PendingDatabaseChange`](cksyncengine-5sie5/pendingdatabasechange.md) — Describes an unsent database modification.
- [`CKSyncEngine.PendingRecordZoneChange`](cksyncengine-5sie5/pendingrecordzonechange.md) — Describes an unsent record modification.
- [`CKSyncEngine.SyncReason`](cksyncengine-5sie5/syncreason.md) — Describes the reason for a sync operation.

### Default Implementations

- [CustomStringConvertible Implementations](cksyncengine-5sie5/customstringconvertible-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Records

- [Local Records](local-records.md) — Manipulate records on-device and save changes to the server.
- [Remote Records](remote-records.md) — Use subscriptions and change tokens to efficiently manage modifications to remote records.
- [Shared Records](shared-records.md) — Share one or more records with other iCloud users.
