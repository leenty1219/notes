---
title: "enumeratorForContactFetchRequest:error:"
path: /documentation/contacts/cncontactstore/enumeratorforcontactfetchrequest:error:
url: https://developer.apple.com/documentation/contacts/cncontactstore/enumeratorforcontactfetchrequest:error:
kind: method
module: Contacts
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# enumeratorForContactFetchRequest:error:

*Instance Method*

Enumerates a contact fetch request.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```occ
- (CNFetchResult<NSEnumerator<CNContact *> *> *) enumeratorForContactFetchRequest:(CNContactFetchRequest *) request error:(NSError **) error;
```

## Parameters

- `request`: The contact fetch request.
- `error`: Error information, if an error occurred.

## Return Value

An enumerator of the records matching the result, or `nil` if there was an error.

## Discussion

Executes the fetch request and returns an enumerator for the results. This can prevent all events from loading into memory at once. An error that occurs during enumeration may throw an exception.

## See Also

### Fetching contacts

- [`enumerateContacts(with:usingBlock:)`](enumeratecontacts(with_usingblock_)~6449e2.md) — Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.
- [`unifiedMeContactWithKeys(toFetch:)`](unifiedmecontactwithkeys(tofetch_)~8ae537.md) — Fetches the unified contact that’s the *me* card.
- [`unifiedContact(withIdentifier:keysToFetch:)`](unifiedcontact(withidentifier_keystofetch_)~7262b2.md) — Fetches a unified contact for the specified contact identifier.
- [`unifiedContacts(matching:keysToFetch:)`](unifiedcontacts(matching_keystofetch_)~1b90b2.md) — Fetches all unified contacts matching the specified predicate.
