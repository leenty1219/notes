---
title: "init(coder:)"
path: /documentation/cloudkit/ckquerysubscription/init(coder:)
url: https://developer.apple.com/documentation/cloudkit/ckquerysubscription/init(coder:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(coder:)

*Initializer*

Creates a query-based subscription from a serialized instance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The coder for decoding the serialized query subscription.

## See Also

### Creating a Subscription

- [`init(recordType:predicate:subscriptionID:options:)`](init(recordtype_predicate_subscriptionid_options_)~98dac5.md) — Creates a named query-based subscription that queries records of a specific type.
