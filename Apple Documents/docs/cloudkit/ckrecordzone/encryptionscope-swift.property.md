---
title: "encryptionScope"
path: /documentation/cloudkit/ckrecordzone/encryptionscope-swift.property
url: https://developer.apple.com/documentation/cloudkit/ckrecordzone/encryptionscope-swift.property
kind: property
module: CloudKit
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# encryptionScope

*Instance Property*

The encryption scope determines the granularity at which CloudKit stores encryption keys within the zone.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var encryptionScope: CKRecordZone.EncryptionScope { get set }
```

## Discussion

Zone encryption scope defaults to `CKRecordZoneEncryptionScopePerRecord` and can only be modified before zone creation. Attempting to change the encryption scope of an existing zone is invalid and results in an error.

Zones using `CKRecordZoneEncryptionScopePerZone` can only use zone-wide sharing and are not compatible with older device OS versions. Refer to `CKRecordZoneEncryptionScope` for more info.
