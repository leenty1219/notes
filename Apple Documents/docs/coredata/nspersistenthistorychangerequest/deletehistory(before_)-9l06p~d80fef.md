---
title: "deleteHistory(before:)"
path: /documentation/coredata/nspersistenthistorychangerequest/deletehistory(before:)-9l06p
url: https://developer.apple.com/documentation/coredata/nspersistenthistorychangerequest/deletehistory(before:)-9l06p
kind: method
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# deleteHistory(before:)

*Type Method*

Purges history older than a given transaction.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class func deleteHistory(before transaction: NSPersistentHistoryTransaction?) -> Self
```

## Parameters

- `transaction`: The transaction that marks the end of the delete history request.

## Return Value

A delete history change request ([`NSPersistentHistoryChangeRequest`](../nspersistenthistorychangerequest.md)) using an end transaction boundary.

## See Also

### Purging History

- [`deleteHistory(before:)`](deletehistory(before_)-7t2th~e16dc4.md) — Purges history older than a given date.
- [`deleteHistory(before:)`](deletehistory(before_)-5kghb~ae83ba.md) — Purges history older than that defined by a given token.
