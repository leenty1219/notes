---
title: "init(recordType:predicate:options:)"
path: /documentation/cloudkit/ckquerysubscription/init(recordtype:predicate:options:)
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/init(recordtype:predicate:options:)
kind: init
module: CloudKit
platforms: "iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS, watchOS 6.0+ (deprecated 6.0), Swift 4.2+"
---

# init(recordType:predicate:options:)

*Initializer*

**Availability:** iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS, watchOS 6.0+ (deprecated 6.0), Swift 4.2+

```swift
convenience init(recordType: CKRecord.RecordType, predicate: NSPredicate, options querySubscriptionOptions: CKQuerySubscription.Options = [.firesOnRecordCreation, .firesOnRecordUpdate, .firesOnRecordDeletion])
```
