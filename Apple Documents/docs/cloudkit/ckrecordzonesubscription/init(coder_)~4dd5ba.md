---
title: "init(coder:)"
path: /documentation/cloudkit/ckrecordzonesubscription/init(coder:)
url: https://developer.apple.com/documentation/cloudkit/ckrecordzonesubscription/init(coder:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(coder:)

*Initializer*

Creates a zone-based subscription from a serialized instance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The coder for decoding the serialized record zone subscription.

## See Also

### Creating a Zone-Based Subscription

- [`init(zoneID:)`](init(zoneid_)~bca5cd.md) — Creates a subscription for all records in the specified record zone. *(deprecated)*
- [`init(zoneID:subscriptionID:)`](init(zoneid_subscriptionid_)~e5538e.md) — Creates a named subscription for all records in the specified record zone.
