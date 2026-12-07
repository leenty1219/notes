---
title: "shouldRefetchContacts"
path: /documentation/contacts/cnsaverequest/shouldrefetchcontacts
url: https://developer.apple.com/documentation/contacts/cnsaverequest/shouldrefetchcontacts
kind: property
module: Contacts
platforms: "iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, visionOS 1.0+"
---

# shouldRefetchContacts

*Instance Property*

A Boolean value that indicates whether to refetch the added and updated contacts after the save request executes.

**Availability:** iOS 15.4+, iPadOS 15.4+, Mac Catalyst 15.4+, macOS 12.3+, visionOS 1.0+

```swift
var shouldRefetchContacts: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md), so the save request refetches added and updated contacts. Set to [`false`](../../swift/false.md) to suppress the refetch behavior and reduce the save request’s execution time.

## See Also

### Configuring the save request

- [`transactionAuthor`](transactionauthor.md) — A string that identifies the author of the transaction.
