---
title: "resultType"
path: /documentation/coredata/nspersistenthistorychangerequest/resulttype
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/resulttype
kind: property
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# resultType

*Instance Property*

The type of result that this request returns.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var resultType: NSPersistentHistoryResultType { get set }
```

## Discussion

This value defaults to [`NSPersistentHistoryResultType.transactionsAndChanges`](../nspersistenthistoryresulttype/transactionsandchanges.md).

## See Also

### Configuring the Request

- [`fetchRequest`](fetchrequest.md) — The specified fetch request, when retrieving history.
