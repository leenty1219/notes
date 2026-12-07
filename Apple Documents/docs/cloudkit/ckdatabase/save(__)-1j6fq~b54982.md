---
title: "save(_:)"
path: /documentation/cloudkit/ckdatabase/save(_:)-1j6fq
url: https://developer.apple.com/documentation/cloudkit/ckdatabase/save(_:)-1j6fq
kind: method
module: CloudKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+"
---

# save(_:)

*Instance Method*

Saves a specific record.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS, watchOS 8.0+

```swift
func save(_ record: CKRecord) async throws -> CKRecord
```

## Parameters

- `record`: The record to save.

## Return Value

The saved record (as it appears on the server)

## Discussion

The save succeeds only when the specified record is new, or is a more recent version than the one on the server.

For information on a more convenient way to save records, see [`modifyRecords(saving:deleting:savePolicy:atomically:)`](modifyrecords(saving_deleting_savepolicy_atomically_)~2b8af8.md).
