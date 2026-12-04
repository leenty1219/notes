---
title: "HKVerifiableClinicalRecordQuery"
path: /documentation/healthkit/hkverifiableclinicalrecordquery
url: https://developer.apple.com/documentation/healthkit/hkverifiableclinicalrecordquery
kind: class
module: HealthKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, visionOS"
---

# HKVerifiableClinicalRecordQuery

*Class*

A query for one-time access to a SMART Health Card or EU Digital COVID Certificate.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, visionOS

```swift
class HKVerifiableClinicalRecordQuery
```

## Overview

> **Note**
>
>  To use Swift concurrency when reading verifiable clinical records, see [`HKVerifiableClinicalRecordQueryDescriptor`](hkverifiableclinicalrecordquerydescriptor.md).

Use an [`HKVerifiableClinicalRecordQuery`](hkverifiableclinicalrecordquery.md) object to request one-time access to a SMART Health Card or EU Digital COVID Certificate. For example, the following code requests cards that represent immunizations within the last six months.

```swift
// Calculate the start and end dates.
var sixMonthsAgo = DateComponents()
sixMonthsAgo.month = -6

let end = Date()
guard let start = Calendar.current.date(byAdding: sixMonthsAgo, to: end) else {
    fatalError("*** Unable to calculate a date using \(end) and \(sixMonthsAgo) ***")
}

// Create the predicate.
let lastSixMonthsPredicate =
HKQuery.predicateForVerifiableClinicalRecords(withRelevantDateWithin: DateInterval(start: start, end: end))

// Create the query for immunization cards.
let query = HKVerifiableClinicalRecordQuery(
    recordTypes: [HKVerifiableClinicalRecordCredentialType.covid19.rawValue,
                  HKVerifiableClinicalRecordCredentialType.immunization.rawValue],
    sourceTypes: [.smartHealthCard, .euDigitalCOVIDCertificate],
    predicate: lastSixMonthsPredicate) { query, records, error in
        
        if let error = error {
            // Handle errors here.
            fatalError("*** An error occurred: \(error.localizedDescription)***")
        }
        
        if let records = records {
            
            // Use the records here.
            for record in records {
                print(record.recordTypes)
                print(record.itemNames)
                print(record.issuedDate)
                print(record.expirationDate ?? "No expiration date.")
            }
        }
    }

// Run the query.
store.execute(query)
```

Unlike other HealthKit queries, you don’t need to request permission to read verifiable health records before running this query. HealthKit prompts the user for permission to read the records each time you run the query.

> **Note**
>
>  Running an [`HKVerifiableClinicalRecordQuery`](hkverifiableclinicalrecordquery.md) requires a special entitlement from Apple, or the query fails with an [`HKError.Code.errorAuthorizationDenied`](hkerror/code/errorauthorizationdenied.md) error. To request the entitlement, see [Request Access to the Verifiable Health Records Entitlement](https://developer.apple.com/contact/request/verifiable-health-records/).

## Topics

### Creating Queries

- [`init(recordTypes:sourceTypes:predicate:resultsHandler:)`](hkverifiableclinicalrecordquery/init(recordtypes_sourcetypes_predicate_resultshandler_)~a337aa.md) — Creates a query for one-time access to a verifiable clinical record.
- [`init(recordTypes:predicate:resultsHandler:)`](hkverifiableclinicalrecordquery/init(recordtypes_predicate_resultshandler_)~2ce964.md) — Creates a query for one-time access to a SMART Health Card.

### Accessing the Metadata

- [`recordTypes`](hkverifiableclinicalrecordquery/recordtypes.md) — The type of records that this query returns.
- [`sourceTypes`](hkverifiableclinicalrecordquery/sourcetypes.md) — The format of the verifiable clinical record.

## Relationships

### Inherits From

- [`HKQuery`](hkquery.md) — An abstract class for all the query classes in HealthKit.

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

### Clinical record queries

- [`HKVerifiableClinicalRecordQueryDescriptor`](hkverifiableclinicalrecordquerydescriptor.md) — A query interface that provides one-time access to a SMART Health Card or EU Digital COVID Certificate using Swift concurrency.
- [`HKVerifiableClinicalRecordSourceType`](hkverifiableclinicalrecordsourcetype.md) — The source type for the verifiable clinical record.
- [`HKVerifiableClinicalRecordCredentialType`](hkverifiableclinicalrecordcredentialtype.md) — The type of record returned by a verifiable clinical record query.
- [`HKDocumentQuery`](hkdocumentquery.md) — A query that returns a snapshot of all matching documents currently saved in the HealthKit store.
