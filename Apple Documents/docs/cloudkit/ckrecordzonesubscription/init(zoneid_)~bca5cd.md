---
title: "init(zoneID:)"
path: /documentation/cloudkit/ckrecordzonesubscription/init(zoneid:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonesubscription/init(zoneid:)
kind: init
module: CloudKit
platforms: "iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)"
---

# init(zoneID:)

*Initializer*

Creates a subscription for all records in the specified record zone.

**Availability:** iOS 10.0+ (deprecated 10.0), iPadOS 10.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.12+ (deprecated 10.12), tvOS 10.0+ (deprecated 10.0), visionOS 1.0+ (deprecated 1.0), watchOS 6.0+ (deprecated 6.0)

```swift
convenience init(zoneID: CKRecordZone.ID)
```

## Parameters

- `zoneID`: The ID of the record zone that contains the records you want to monitor. This parameter must not be `nil`.

## Discussion

The subscription that this method returns is a zone-based subscription that generates push notifications when CloudKit changes any of the specified record zone’s records.

## See Also

### Creating a Zone-Based Subscription

- [`init(zoneID:subscriptionID:)`](init(zoneid_subscriptionid_)~e5538e.md) — Creates a named subscription for all records in the specified record zone.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a zone-based subscription from a serialized instance.
