---
title: "CKRecordZoneDefaultName"
path: /documentation/cloudkit/ckrecordzonedefaultname-8mfij
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonedefaultname-8mfij
kind: var
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# CKRecordZoneDefaultName

*Global Variable*

The default record zone’s name.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```occ
extern NSString * const CKRecordZoneDefaultName;
```

## Discussion

Use this value when you need to refer to the default zone by name, such as when creating a zone ID. The default zone has no special capabilities.

## See Also

### Getting the Default Record Zone

- [`default()`](ckrecordzone/default().md) — Returns the default record zone.
