---
title: "deleteHistory(before:)"
path: /documentation/coredata/nspersistenthistorychangerequest/deletehistory(before:)-7t2th
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/deletehistory(before:)-7t2th
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# deleteHistory(before:)

*Type Method*

Purges history older than a given date.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func deleteHistory(before date: Date) -> Self
```

## Parameters

- `date`: The date used to define the end of the delete history request.

## Return Value

A delete history change request ([`NSPersistentHistoryChangeRequest`](../nspersistenthistorychangerequest.md)) using an end date boundary.

## See Also

### Purging History

- [`deleteHistory(before:)`](deletehistory(before_)-5kghb~ae83ba.md) — Purges history older than that defined by a given token.
- [`deleteHistory(before:)`](deletehistory(before_)-9l06p~d80fef.md) — Purges history older than a given transaction.
