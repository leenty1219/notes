---
title: "CKQueryOperation"
path: /documentation/cloudkit/ckqueryoperation
url: https://developer.apple.com/documentation/cloudkit/ckqueryoperation
kind: class
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKQueryOperation

*Class*

An operation for executing queries in a database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
class CKQueryOperation
```

## Overview

A `CKQueryOperation` object is a concrete operation that you can use to execute queries. A query operation applies query parameters to the specified database and record zone, delivering any matching records asynchronously to the handlers that you provide.

To perform a new search:

1. Initialize a `CKQueryOperation` object with a [`CKQuery`](ckquery.md) object that contains the search criteria and sorting information for the records you want.
2. Assign a handler to the [`queryCompletionBlock`](ckqueryoperation/querycompletionblock.md) property so that you can process the results and execute the operation.

   If the search yields many records, the operation object may deliver a portion of the total results to your blocks immediately, along with a cursor for obtaining the remaining records. Use the cursor to initialize and execute a separate `CKQueryOperation` instance when you’re ready to process the next batch of results.
3. Optionally, configure the results by specifying values for the [`resultsLimit`](ckqueryoperation/resultslimit.md) and [`desiredKeys`](ckqueryoperation/desiredkeys-4a6vy.md) properties.
4. Pass the query operation object to the [`add(_:)`](ckdatabase/add(__)~29d7c7.md) method of the target database to execute the operation.

CloudKit restricts queries to the records in a single record zone. For new queries, you specify the zone when you initialize the query operation object. For cursor-based queries, the cursor contains the zone information. To search for records in multiple zones, you must create a separate `CKQueryOperation` object for each zone you want to search, although you can initialize each of them with the same [`CKQuery`](ckquery.md) object.

If you assign a handler to the operation’s [`completionBlock`](../foundation/operation/completionblock.md) property, the operation calls it after it executes and returns any results. Use a handler to perform housekeeping tasks for the operation, but don’t use it to process the results of the operation. The handler you provide should manage any failures, whether due to an error or an explicit cancellation.

## Topics

### Creating a Query Operation

- [`init(query:)`](ckqueryoperation/init(query_)~725a7d.md) — Creates an operation that searches for records in the specified record zone.
- [`init(cursor:)`](ckqueryoperation/init(cursor_)~4b6299.md) — Creates an operation with additional results from a previous search.
- [`init()`](ckqueryoperation/init().md) — Creates an empty query operation.

### Configuring the Query Operation

- [`query`](ckqueryoperation/query.md) — The query for the search.
- [`cursor`](ckqueryoperation/cursor-swift.property.md) — The cursor for continuing the search.
- [`CKQueryOperation.Cursor`](ckqueryoperation/cursor-swift.class.md) — An object that marks the stopping point for a query and the starting point for retrieving the remaining results.
- [`zoneID`](ckqueryoperation/zoneid.md) — The ID of the record zone that contains the records to search.
- [`resultsLimit`](ckqueryoperation/resultslimit.md) — The maximum number of records to return at one time.
- [`maximumResults`](ckqueryoperation/maximumresults.md) — A constant value that represents the maximum number of results CloudKit retrieves.
- [`desiredKeys`](ckqueryoperation/desiredkeys-7qrse.md) — The fields of the records to fetch.

### Processing the Query Results

- [`recordFetchedBlock`](ckqueryoperation/recordfetchedblock.md) — The closure to execute when a record becomes available. *(deprecated)*
- [`queryCompletionBlock`](ckqueryoperation/querycompletionblock.md) — The closure to execute after CloudKit retrieves all of the records. *(deprecated)*

### Instance Properties

- [`queryResultBlock`](ckqueryoperation/queryresultblock.md) — The closure to execute after CloudKit retrieves all of the records.
- [`recordMatchedBlock`](ckqueryoperation/recordmatchedblock-2qze7.md) — The closure to execute when a record match is available.

## Relationships

### Inherits From

- [`CKDatabaseOperation`](ckdatabaseoperation.md) — The abstract base class for operations that act upon databases in CloudKit.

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

### Queries

- [`CKQuery`](ckquery.md) — A query that describes the criteria to apply when searching for records in a database.
- [`CKLocationSortDescriptor`](cklocationsortdescriptor.md) — An object for sorting records that contain location data.
