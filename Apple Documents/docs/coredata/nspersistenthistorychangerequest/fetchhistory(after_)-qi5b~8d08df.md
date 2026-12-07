---
title: "fetchHistory(after:)"
path: /documentation/coredata/nspersistenthistorychangerequest/fetchhistory(after:)-qi5b
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/fetchhistory(after:)-qi5b
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# fetchHistory(after:)

*Type Method*

Retrieves history since a given date.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func fetchHistory(after date: Date) -> Self
```

## Parameters

- `date`: The date used to define the start of the fetch history.

## Return Value

A persistent history fetch request ([`NSPersistentHistoryChangeRequest`](../nspersistenthistorychangerequest.md)) with an initial date boundary.

## Mentioned in

- [Consuming relevant store changes](../consuming-relevant-store-changes.md)

## See Also

### Fetching History

- [`fetchHistory(after:)`](fetchhistory(after_)-3rmfm~a76705.md) — Retrieves the request history after a given token.
- [`fetchHistory(after:)`](fetchhistory(after_)-9cuj5~97503b.md) — Retrieves history since a given transaction.
- [`fetchHistory(withFetch:)`](fetchhistory(withfetch_)~a783b8.md) — Retrieves history based on a fetch request.
