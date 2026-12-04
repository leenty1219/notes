---
title: "includeGroupChanges"
path: /documentation/contacts/cnchangehistoryfetchrequest/includegroupchanges
url: https://developer.apple.com/documentation/contacts/cnchangehistoryfetchrequest/includegroupchanges
kind: property
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# includeGroupChanges

*Instance Property*

A Boolean value that indicates whether the fetch should also return group changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var includeGroupChanges: Bool { get set }
```

## Discussion

Specify [`true`](../../swift/true.md) to receive group changes. Default is [`false`](../../swift/false.md).

## See Also

### Configuring the fetch request

- [`additionalContactKeyDescriptors`](additionalcontactkeydescriptors.md) — An array of contact property keys or key descriptors from contact objects to fetch in the returned contacts.
- [`excludedTransactionAuthors`](excludedtransactionauthors.md) — An array of strings that identify transaction authors to exclude from the fetch results.
- [`mutableObjects`](mutableobjects.md) — A Boolean value that indicates whether the fetch should return mutable contacts and groups.
- [`shouldUnifyResults`](shouldunifyresults.md) — A Boolean value that indicates whether the fetch should return contact changes as unified contacts.
- [`startingToken`](startingtoken.md) — An opaque token that indicates a point in history in the user’s Contacts database.
