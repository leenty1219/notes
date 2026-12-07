---
title: "init()"
path: /documentation/cloudkit/ckmodifyrecordsoperation/init()
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordsoperation/init()
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init()

*Initializer*

Creates an empty modify records operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init()
```

## Discussion

You must set at least one of the [`recordsToSave`](recordstosave.md) or [`recordIDsToDelete`](recordidstodelete.md) properties before you execute the operation.

## See Also

### Creating a Modify Record Operation

- [`init(recordsToSave:recordIDsToDelete:)`](init(recordstosave_recordidstodelete_)~94b942.md) — Creates an operation for modifying the specified records.
