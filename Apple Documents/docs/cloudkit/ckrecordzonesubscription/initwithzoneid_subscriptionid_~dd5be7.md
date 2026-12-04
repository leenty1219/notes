---
title: "initWithZoneID:subscriptionID:"
path: /documentation/cloudkit/ckrecordzonesubscription/initwithzoneid:subscriptionid:
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonesubscription/initwithzoneid:subscriptionid:
kind: method
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# initWithZoneID:subscriptionID:

*Instance Method*

Creates a named subscription for all records in the specified record zone.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```occ
- (instancetype) initWithZoneID:(CKRecordZoneID *) zoneID subscriptionID:(CKSubscriptionID) subscriptionID;
```

## Parameters

- `zoneID`: The ID of the record zone that contains the records you want to monitor. This parameter must not be `nil`.
- `subscriptionID`: The subscription’s name. It must be unique in the container, and must not be `nil` or an empty string.

## Discussion

The subscription that this method returns is a zone-based subscription that generates push notifications when CloudKit changes any of the specified record zone’s records.

## See Also

### Creating a Zone-Based Subscription

- [`init(zoneID:)`](init(zoneid_)~bca5cd.md) — Creates a subscription for all records in the specified record zone. *(deprecated)*
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a zone-based subscription from a serialized instance.
