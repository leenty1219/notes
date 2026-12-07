---
title: "init(coder:)"
path: /documentation/cloudkit/ckdatabasesubscription/init(coder:)
url: https://developer.apple.com/documentation/cloudkit/ckdatabasesubscription/init(coder:)
kind: init
module: CloudKit
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(coder:)

*Initializer*

Creates a database subscription from a serialized instance.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The object that decodes the serialized database subscription.

## See Also

### Creating a Database Subscription

- [`init()`](init().md) — Creates an empty database subscription. *(deprecated)*
- [`init(subscriptionID:)`](init(subscriptionid_)~87afb6.md) — Creates a named subscription for all records in a database.
