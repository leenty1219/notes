---
title: "firesOnRecordDeletion"
path: /documentation/cloudkit/ckquerysubscription/options/firesonrecorddeletion
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/options/firesonrecorddeletion
kind: property
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# firesOnRecordDeletion

*Type Property*

An option that instructs CloudKit to send a push notification when it deletes a record that matches a subscription’s criteria.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var firesOnRecordDeletion: CKQuerySubscription.Options { get }
```

## See Also

### Accessing Subscription Options

- [`firesOnRecordCreation`](firesonrecordcreation.md) — An option that instructs CloudKit to send a push notification when it creates a record that matches a subscription’s criteria.
- [`firesOnRecordUpdate`](firesonrecordupdate.md) — An option that instructs CloudKit to send a push notification when it modifies a record that matches a subscription’s criteria.
- [`firesOnce`](firesonce.md) — An option that instructs CloudKit to send a push notification only once.
