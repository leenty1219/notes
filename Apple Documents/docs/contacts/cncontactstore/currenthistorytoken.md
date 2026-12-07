---
title: "currentHistoryToken"
path: /documentation/contacts/cncontactstore/currenthistorytoken
url: https://developer.apple.com/documentation/contacts/cncontactstore/currenthistorytoken
kind: property
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# currentHistoryToken

*Instance Property*

The current history token.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var currentHistoryToken: Data? { get }
```

## Discussion

When fetching contacts or change history events, use the token on [`CNFetchResult`](../cnfetchresult.md) instead.
