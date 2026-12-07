---
title: "transactionAuthor"
path: /documentation/contacts/cnsaverequest/transactionauthor
url: https://developer.apple.com/documentation/contacts/cnsaverequest/transactionauthor
kind: property
module: Contacts
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+"
---

# transactionAuthor

*Instance Property*

A string that identifies the author of the transaction.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, visionOS 1.0+

```swift
var transactionAuthor: String? { get set }
```

## Discussion

Specify a string to identify a transaction author when you save changes. Then, when you configure a [`CNChangeHistoryFetchRequest`](../cnchangehistoryfetchrequest.md), provide the same string in [`excludedTransactionAuthors`](../cnchangehistoryfetchrequest/excludedtransactionauthors.md) to prevent fetching changes that the author already knows about.

## See Also

### Configuring the save request

- [`shouldRefetchContacts`](shouldrefetchcontacts.md) — A Boolean value that indicates whether to refetch the added and updated contacts after the save request executes.
