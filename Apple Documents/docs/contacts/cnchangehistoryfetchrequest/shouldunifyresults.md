---
title: "shouldUnifyResults"
path: /documentation/contacts/cnchangehistoryfetchrequest/shouldunifyresults
url: https://developer.apple.com/documentation/contacts/cnchangehistoryfetchrequest/shouldunifyresults
kind: property
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# shouldUnifyResults

*Instance Property*

A Boolean value that indicates whether the fetch should return contact changes as unified contacts.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
var shouldUnifyResults: Bool { get set }
```

## Discussion

If [`true`](../../swift/true.md), the fetch returns unified contact history. Otherwise the system returns individual contact history. A unified contact is the aggregation of properties from a set of linked individual contacts. If an individual contact is not linked then the unified contact is simply that individual contact.

## See Also

### Configuring the fetch request

- [`additionalContactKeyDescriptors`](additionalcontactkeydescriptors.md) — An array of contact property keys or key descriptors from contact objects to fetch in the returned contacts.
- [`excludedTransactionAuthors`](excludedtransactionauthors.md) — An array of strings that identify transaction authors to exclude from the fetch results.
- [`includeGroupChanges`](includegroupchanges.md) — A Boolean value that indicates whether the fetch should also return group changes.
- [`mutableObjects`](mutableobjects.md) — A Boolean value that indicates whether the fetch should return mutable contacts and groups.
- [`startingToken`](startingtoken.md) — An opaque token that indicates a point in history in the user’s Contacts database.
