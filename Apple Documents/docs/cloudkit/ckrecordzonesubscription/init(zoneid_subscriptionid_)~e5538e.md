---
title: "init(zoneID:subscriptionID:)"
path: /documentation/cloudkit/ckrecordzonesubscription/init(zoneid:subscriptionid:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonesubscription/init(zoneid:subscriptionid:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 6.0+, Swift 4.2+"
---

# init(zoneID:subscriptionID:)

*Initializer*

Creates a named subscription for all records in the specified record zone.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS, watchOS 6.0+, Swift 4.2+

```swift
convenience init(zoneID: CKRecordZone.ID, subscriptionID: CKSubscription.ID)
```

## Parameters

- `zoneID`: The ID of the record zone that contains the records you want to monitor.
- `subscriptionID`: The subscription’s name. It must be unique in the container and must not be an empty string.

## Discussion

The subscription that this method returns is a zone-based subscription that generates push notifications when CloudKit changes any of the specified record zone’s records.

## See Also

### Creating a Zone-Based Subscription

- [`init(zoneID:)`](init(zoneid_)~bca5cd.md) — Creates a subscription for all records in the specified record zone. *(deprecated)*
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a zone-based subscription from a serialized instance.
