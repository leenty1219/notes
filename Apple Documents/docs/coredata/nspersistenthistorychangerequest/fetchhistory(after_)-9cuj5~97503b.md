---
title: "fetchHistory(after:)"
path: /documentation/coredata/nspersistenthistorychangerequest/fetchhistory(after:)-9cuj5
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/fetchhistory(after:)-9cuj5
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# fetchHistory(after:)

*Type Method*

Retrieves history since a given transaction.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func fetchHistory(after transaction: NSPersistentHistoryTransaction?) -> Self
```

## Parameters

- `transaction`: The transaction that marks the beginning of the history request.

## Return Value

A persistent history fetch request ([`NSPersistentHistoryChangeRequest`](../nspersistenthistorychangerequest.md)) with an initial transaction boundary.

## See Also

### Fetching History

- [`fetchHistory(after:)`](fetchhistory(after_)-qi5b~8d08df.md) — Retrieves history since a given date.
- [`fetchHistory(after:)`](fetchhistory(after_)-3rmfm~a76705.md) — Retrieves the request history after a given token.
- [`fetchHistory(withFetch:)`](fetchhistory(withfetch_)~a783b8.md) — Retrieves history based on a fetch request.
