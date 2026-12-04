---
title: "recordZoneIDsToDelete"
path: /documentation/cloudkit/ckmodifyrecordzonesoperation/recordzoneidstodelete
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordzonesoperation/recordzoneidstodelete
kind: property
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# recordZoneIDsToDelete

*Instance Property*

The IDs of the record zones to delete permanently from the database.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
var recordZoneIDsToDelete: [CKRecordZone.ID]? { get set }
```

## Discussion

The initial value of the property is the array of zone IDs that you provide to the [`init(recordZonesToSave:recordZoneIDsToDelete:)`](init(recordzonestosave_recordzoneidstodelete_)~c3a743.md) method. You can modify this array as necessary before you execute the operation. The record zones must all target the same database. You can specify `nil`, or an empty array, for this property.

If you intend to change the value of this property, do so before you execute the operation or submit the operation to a queue.

## See Also

### Configuring the Modify Zones Operation

- [`recordZonesToSave`](recordzonestosave.md) — The record zones to save to the database.
