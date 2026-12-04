---
title: "init(fetchRequest:)"
path: /documentation/coredata/nsbatchdeleterequest/init(fetchrequest:)
url: https://developer.apple.com/documentation/coredata/nsbatchdeleterequest/init(fetchrequest:)
kind: init
module: Core Data
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(fetchRequest:)

*Initializer*

Creates a request that deletes the results of the specified fetch request.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(fetchRequest fetch: NSFetchRequest<any NSFetchRequestResult>)
```

## Parameters

- `fetch`: The fetch request that identifies the managed objects to delete.

## See Also

### Creating a Request

- [`init(objectIDs:)`](init(objectids_)~22c193.md) — Creates a request that deletes the managed objects with the specified identifiers.
