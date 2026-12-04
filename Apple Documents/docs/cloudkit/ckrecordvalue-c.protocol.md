---
title: "CKRecordValue"
path: /documentation/cloudkit/ckrecordvalue-c.protocol
url: https://developer.apple.com/documentation/cloudkit/ckrecordvalue-c.protocol
kind: protocol
module: CloudKit
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CKRecordValue

*Protocol*

The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```occ
@protocol CKRecordValue <NSObject>
```

## Overview

CloudKit supports the following classes that adopt this protocol:

- [`NSString`](../foundation/nsstring.md)
- [`NSNumber`](../foundation/nsnumber.md)
- [`NSArray`](../foundation/nsarray.md)
- [`NSDate`](../foundation/nsdate.md)
- [`NSData`](../foundation/nsdata.md)
- [`CKRecord.Reference`](ckrecord/reference.md)
- [`CKAsset`](ckasset.md)
- [`CLLocation`](../corelocation/cllocation.md)

Don’t adopt this protocol in your custom classes. CloudKit doesn’t support writing custom data types to the server. Attempting to do so results in an error.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`CKAsset`](ckasset.md) — An external file that belongs to a record.
- [`CKRecord.Reference`](ckrecord/reference.md) — A relationship between two records in a record zone.

## See Also

### Core objects

- [`CKContainer`](ckcontainer.md) — A conduit to your app’s databases.
- [`CKDatabase`](ckdatabase.md) — An object that represents a collection of record zones and subscriptions.
- [`CKOperationGroup`](ckoperationgroup.md) — An explicit association between two or more operations.
