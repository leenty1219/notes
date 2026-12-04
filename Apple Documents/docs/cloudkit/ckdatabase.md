---
title: "CKDatabase"
path: /documentation/cloudkit/ckdatabase
url: https://developer.apple.com/documentation/cloudkit/ckdatabase
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKDatabase

*Class*

An object that represents a collection of record zones and subscriptions.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKDatabase
```

## Mentioned in

- [Deciding whether CloudKit is right for your app](deciding-whether-cloudkit-is-right-for-your-app.md)

## Overview

A database takes requests and operations and applies them to the objects it contains, whether that’s record zones, records, or subscriptions. Each of your app’s users has access to the three separate databases:

- A public database that’s accessible to all users of your app.
- A private database that’s accessible only to the user of the current device.
- A shared database that’s accessible only to the user of the current device, which contains records that other iCloud users share with them.

The public database is always available, even when the device doesn’t have an active iCloud account. In this scenario, your app can fetch specific records and perform searches, but it can’t create or modify records. CloudKit requires an iCloud account for writing to the public database so it can identify the authors of any changes. All access to the private and shared databases requires an iCloud account.

You don’t create instances of [`CKDatabase`](ckdatabase.md), nor do you subclass it. Instead, you access the required database using one of your app’s containers. For more information, see [`CKContainer`](ckcontainer.md).

By default, CloudKit executes the methods in this class with a low-priority quality of service (QoS). To use a higher-priority QoS, perform the following:

1. Create an instance of [`CKOperation.Configuration`](ckoperation/configuration-swift.class.md) and set its [`qualityOfService`](ckoperation/configuration-swift.class/qualityofservice.md) property to the preferred value.
2. Call the databaseʼs [`configuredWith(configuration:group:body:)`](ckdatabase/configuredwith(configuration_group_body_)-637p1~2d75e7.md) method and provide the configuration and a trailing closure.
3. In the closure, use the provided database to execute the relevant methods at the preferred QoS.

```swift
func fetchRecords(
    with ids: [CKRecord.ID]
) async throws -> [CKRecord.ID: Result<CKRecord, any Error>] {

    // Get a reference to the user's private database.
    let database = CKContainer.default().privateCloudDatabase

    // Create a configuration with a higher-priority quality of service.
    let config = CKOperation.Configuration()
    config.qualityOfService = .userInitiated

    // Configure the database and execute the fetch.
    return try await database.configuredWith(configuration: config) { db in
        try await db.records(for: ids)
    }
}
```

## Topics

### Configuring Database Requests

- [`configuredWith(configuration:group:body:)`](ckdatabase/configuredwith(configuration_group_body_)-637p1~2d75e7.md) — Applies a temporary configuration to the database within the scope of a closure that supports concurrency.
- [`configuredWith(configuration:group:body:)`](ckdatabase/configuredwith(configuration_group_body_)-12vrs~7588e3.md) — Applies a temporary configuration to the database within the scope of a closure.

### Fetching Records

- [`records(for:desiredKeys:)`](ckdatabase/records(for_desiredkeys_)~97c1e5.md) — Fetches the specified records and returns them to an awaiting caller.
- [`fetch(withRecordIDs:desiredKeys:completionHandler:)`](ckdatabase/fetch(withrecordids_desiredkeys_completionhandler_)~85e066.md) — Fetches the specified records and delivers them to a completion handler.
- [`fetch(withRecordID:completionHandler:)`](ckdatabase/fetch(withrecordid_completionhandler_)~32e038.md) — Fetches a specific record.

### Querying Records

- [`records(matching:inZoneWith:desiredKeys:resultsLimit:)`](ckdatabase/records(matching_inzonewith_desiredkeys_resultslimit_)~f36539.md) — Searches for records that match a predicate and returns them to an awaiting caller.
- [`records(continuingMatchFrom:desiredKeys:resultsLimit:)`](ckdatabase/records(continuingmatchfrom_desiredkeys_resultslimit_)~881c73.md) — Retrieves the next batch of records from an existing search and returns them to an awaiting caller.
- [`fetch(withQuery:inZoneWith:desiredKeys:resultsLimit:completionHandler:)`](ckdatabase/fetch(withquery_inzonewith_desiredkeys_resultslimit_completionhandler_)~7d406f.md) — Searches for records that match a predicate and delivers them to a completion handler.
- [`fetch(withCursor:desiredKeys:resultsLimit:completionHandler:)`](ckdatabase/fetch(withcursor_desiredkeys_resultslimit_completionhandler_)~eae11a.md) — Retrieves the next batch of records from an existing search and delivers them to a completion handler.
- [`perform(_:inZoneWith:completionHandler:)`](ckdatabase/perform(__inzonewith_completionhandler_)~cde7a1.md) — Searches for records matching a predicate in the specified record zone. *(deprecated)*
- [`records(matching:inZoneWith:)`](ckdatabase/records(matching_inzonewith_)~568dde.md) — Searches for records in the specified record zone and returns them to an awaiting caller. *(deprecated)*

### Modifying Records

- [`modifyRecords(saving:deleting:savePolicy:atomically:)`](ckdatabase/modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md) — Modifies the specified records and returns the results to an awaiting caller.
- [`modifyRecords(saving:deleting:savePolicy:atomically:completionHandler:)`](ckdatabase/modifyrecords(saving_deleting_savepolicy_atomically_completionhandler_)~1dc9cf.md) — Modifies the specified records and delivers the results to a completion handler.
- [`CKModifyRecordsOperation.RecordSavePolicy`](ckmodifyrecordsoperation/recordsavepolicy.md) — Constants that indicate which policy to apply when saving records.
- [`save(_:completionHandler:)`](ckdatabase/save(__completionhandler_)-3tatz~000675.md) — Saves a specific record.
- [`delete(withRecordID:completionHandler:)`](ckdatabase/delete(withrecordid_completionhandler_)~9f6253.md) — Deletes a specific record.

### Fetching Record Zones

- [`recordZones(for:)`](ckdatabase/recordzones(for_)~e29288.md) — Fetches the specified record zones and returns them to an awaiting caller.
- [`fetch(withRecordZoneIDs:completionHandler:)`](ckdatabase/fetch(withrecordzoneids_completionhandler_)~5d97bb.md) — Fetches the specified record zones and delivers them to a completion handler.
- [`fetchAllRecordZones(completionHandler:)`](ckdatabase/fetchallrecordzones(completionhandler_)~c3814c.md) — Fetches all record zones from the current database.
- [`fetch(withRecordZoneID:completionHandler:)`](ckdatabase/fetch(withrecordzoneid_completionhandler_)~b821e8.md) — Fetches a specific record zone.

### Modifying Record Zones

- [`modifyRecordZones(saving:deleting:)`](ckdatabase/modifyrecordzones(saving_deleting_)~60f2c6.md) — Modifies the specified record zones and returns the results to an awaiting caller.
- [`modifyRecordZones(saving:deleting:completionHandler:)`](ckdatabase/modifyrecordzones(saving_deleting_completionhandler_)~d830a7.md) — Modifies the specified record zones and delivers the results to a completion handler.
- [`save(_:completionHandler:)`](ckdatabase/save(__completionhandler_)-32ffr~620f27.md) — Saves a specific record zone.
- [`delete(withRecordZoneID:completionHandler:)`](ckdatabase/delete(withrecordzoneid_completionhandler_)~4a7b05.md) — Deletes a specific record zone.

### Fetching Subscriptions

- [`subscriptions(for:)`](ckdatabase/subscriptions(for_)~ccfbea.md) — Fetches the specified subscriptions and returns them to an awaiting caller.
- [`fetch(withSubscriptionIDs:completionHandler:)`](ckdatabase/fetch(withsubscriptionids_completionhandler_)~5dc7e7.md) — Fetches the specified subscriptions and delivers them to a completion handler.
- [`subscription(for:)`](ckdatabase/subscription(for_)~74212e.md) — Fetches a specific subscription and returns it to an awaiting caller.
- [`fetch(withSubscriptionID:completionHandler:)`](ckdatabase/fetch(withsubscriptionid_completionhandler_)~615b7f.md) — Fetches a specific subscription and delivers it to a completion handler.
- [`fetchAllSubscriptions(completionHandler:)`](ckdatabase/fetchallsubscriptions(completionhandler_)~c738fe.md) — Fetches all subscriptions from the current database.

### Modifying Subscriptions

- [`modifySubscriptions(saving:deleting:)`](ckdatabase/modifysubscriptions(saving_deleting_)~768c39.md) — Modifies the specified subscriptions and returns the results to an awaiting caller.
- [`modifySubscriptions(saving:deleting:completionHandler:)`](ckdatabase/modifysubscriptions(saving_deleting_completionhandler_)~433cfc.md) — Modifies the specified subscriptions and delivers the results to a completion handler.
- [`save(_:completionHandler:)`](ckdatabase/save(__completionhandler_)-9pona~6c00b8.md) — Saves a specific subscription.
- [`deleteSubscription(withID:)`](ckdatabase/deletesubscription(withid_)~1ee816.md) — Deletes a specific subscription and returns the deleted subscription’s identifier to an awaiting caller.
- [`delete(withSubscriptionID:completionHandler:)`](ckdatabase/delete(withsubscriptionid_completionhandler_)~ca4f61.md) — Deletes a specific subscription and delivers the deleted subscription’s identifier to a completion handler.

### Fetching Changes

- [`databaseChanges(since:resultsLimit:)`](ckdatabase/databasechanges(since_resultslimit_)~92e3c7.md) — Fetches all modified record zones and returns them to an awaiting caller.
- [`fetchDatabaseChanges(since:resultsLimit:completionHandler:)`](ckdatabase/fetchdatabasechanges(since_resultslimit_completionhandler_)~fc07f5.md) — Fetches all modified record zones and delivers them to a completion handler.
- [`CKDatabase.DatabaseChange`](ckdatabase/databasechange.md) — Objects that indicate the type of database change.
- [`recordZoneChanges(inZoneWith:since:desiredKeys:resultsLimit:)`](ckdatabase/recordzonechanges(inzonewith_since_desiredkeys_resultslimit_)~7ee862.md) — Fetches all modified records from a specific record zone and returns them to an awaiting caller.
- [`fetchRecordZoneChanges(inZoneWith:since:desiredKeys:resultsLimit:completionHandler:)`](ckdatabase/fetchrecordzonechanges(inzonewith_since_desiredkeys_resultslimit_completionhandler_)~326d6c.md) — Fetches all modified records from a specific record zone and delivers them to a completion handler.
- [`CKDatabase.RecordZoneChange`](ckdatabase/recordzonechange.md) — Objects that indicate the type of record zone change.

### Running Operations

- [`add(_:)`](ckdatabase/add(__)~29d7c7.md) — Executes the specified operation in the current database.

### Getting the Database Type

- [`databaseScope`](ckdatabase/databasescope.md) — The type of database.
- [`CKDatabase.Scope`](ckdatabase/scope.md) — Constants that represent the scope of a database.

### Instance Methods

- [`allRecordZones()`](ckdatabase/allrecordzones().md) — Fetches all record zones from the current database.
- [`allSubscriptions()`](ckdatabase/allsubscriptions().md) — Fetches all subscriptions from the current database.
- [`deleteRecord(withID:)`](ckdatabase/deleterecord(withid_)~542403.md) — Deletes a specific record.
- [`deleteRecordZone(withID:)`](ckdatabase/deleterecordzone(withid_)~d5efd5.md) — Deletes a specific record zone.
- [`perform(_:inZoneWith:)`](ckdatabase/perform(__inzonewith_)~0407b9.md) — Searches for records matching a predicate in the specified record zone. *(deprecated)*
- [`record(for:)`](ckdatabase/record(for_)~d7a93d.md) — Fetches a specific record.
- [`recordZone(for:)`](ckdatabase/recordzone(for_)~2e7d19.md) — Fetches a specific record zone.
- [`save(_:)`](ckdatabase/save(__)-1j6fq~b54982.md) — Saves a specific record.
- [`save(_:)`](ckdatabase/save(__)-69wq8~2d0391.md) — Saves a specific subscription.
- [`save(_:)`](ckdatabase/save(__)-7btlo~bc669a.md) — Saves a specific record zone.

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

- [`CKContainer`](ckcontainer.md) — A conduit to your app’s databases.
- [`CKOperationGroup`](ckoperationgroup.md) — An explicit association between two or more operations.
