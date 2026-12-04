---
title: "update(withValues:version:)"
path: /documentation/coredata/nsincrementalstorenode/update(withvalues:version:)
url: https://developer.apple.com/documentation/coredata/nsincrementalstorenode/update(withvalues:version:)
kind: method
module: Core Data
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# update(withValues:version:)

*Instance Method*

Update the values and version to reflect new data being saved to or loaded from the external store.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func update(withValues values: [String : Any], version: UInt64)
```

## Parameters

- `values`: A dictionary containing updated values, in the same format as that described in [`init(objectID:withValues:version:)`](init(objectid_withvalues_version_)~3ac5d1.md).
- `version`: The version number for the transaction.

## Discussion

Update the values and version to reflect new data being saved to or loaded from the external store.  // The values dictionary is in the same format as the initializer

## See Also

### Managing Node Data

- [`objectID`](objectid.md) — The object ID that identifies the data stored by the receiver.
- [`value(for:)`](value(for_)~458305.md) — Returns the value for the given property.
- [`version`](version.md) — The version of data in the receiver.
