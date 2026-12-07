---
title: "init()"
path: /documentation/cloudkit/ckmodifyrecordzonesoperation/init()
url: https://developer.apple.com/documentation/cloudkit/ckmodifyrecordzonesoperation/init()
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init()

*Initializer*

Creates an empty modify record zones operation.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init()
```

## Discussion

You must set at least one of the [`recordZonesToSave`](recordzonestosave.md) or [`recordZoneIDsToDelete`](recordzoneidstodelete.md) properties before you execute the operation.

## See Also

### Creating a Modify Zones Operation

- [`init(recordZonesToSave:recordZoneIDsToDelete:)`](init(recordzonestosave_recordzoneidstodelete_)~c3a743.md) — Creates an operation for modifying the specified record zones.
