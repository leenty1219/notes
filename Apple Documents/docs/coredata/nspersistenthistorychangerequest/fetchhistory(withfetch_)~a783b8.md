---
title: "fetchHistory(withFetch:)"
path: /documentation/coredata/nspersistenthistorychangerequest/fetchhistory(withfetch:)
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/fetchhistory(withfetch:)
kind: method
module: Core Data
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# fetchHistory(withFetch:)

*Type Method*

Retrieves history based on a fetch request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func fetchHistory(withFetch fetchRequest: NSFetchRequest<any NSFetchRequestResult>) -> Self
```

## Parameters

- `fetchRequest`: The fetch request that defines the history bounds.

## Return Value

A persistent history fetch request ([`NSPersistentHistoryChangeRequest`](../nspersistenthistorychangerequest.md)) built using an existing fetch request.

## See Also

### Fetching History

- [`fetchHistory(after:)`](fetchhistory(after_)-qi5b~8d08df.md) — Retrieves history since a given date.
- [`fetchHistory(after:)`](fetchhistory(after_)-3rmfm~a76705.md) — Retrieves the request history after a given token.
- [`fetchHistory(after:)`](fetchhistory(after_)-9cuj5~97503b.md) — Retrieves history since a given transaction.
