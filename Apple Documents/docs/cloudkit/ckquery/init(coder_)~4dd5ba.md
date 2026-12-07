---
title: "init(coder:)"
path: /documentation/cloudkit/ckquery/init(coder:)
url: https://developer.apple.com/documentation/cloudkit/ckquery/init(coder:)
kind: init
module: CloudKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+"
---

# init(coder:)

*Initializer*

Creates a query from a serialized instance.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS, visionOS 1.0+, watchOS 3.0+

```swift
init(coder aDecoder: NSCoder)
```

## Parameters

- `aDecoder`: The coder to use when deserializing the query.

## See Also

### Creating a Query

- [`init(recordType:predicate:)`](init(recordtype_predicate_)~b7cf49.md) — Creates a query with the specified record type and predicate.
