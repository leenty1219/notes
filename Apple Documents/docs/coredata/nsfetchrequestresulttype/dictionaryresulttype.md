---
title: "dictionaryResultType"
path: /documentation/coredata/nsfetchrequestresulttype/dictionaryresulttype
url: https://developer.apple.com/documentation/coredata/nsfetchrequestresulttype/dictionaryresulttype
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryResultType

*Type Property*

The request returns dictionaries.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
static var dictionaryResultType: NSFetchRequestResultType { get }
```

## Discussion

See also [`includesPendingChanges`](../nsfetchrequest/includespendingchanges.md) and [`propertiesToFetch`](../nsfetchrequest/propertiestofetch.md).

## See Also

### Result Types

- [`managedObjectResultType`](managedobjectresulttype.md) — The request returns managed objects.
- [`managedObjectIDResultType`](managedobjectidresulttype.md) — The request returns managed object IDs.
- [`countResultType`](countresulttype.md) — The request returns the count of the objects that match the request.
