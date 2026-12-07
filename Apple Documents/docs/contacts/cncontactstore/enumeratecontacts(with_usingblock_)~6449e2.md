---
title: "enumerateContacts(with:usingBlock:)"
path: /documentation/contacts/cncontactstore/enumeratecontacts(with:usingblock:)
url: https://developer.apple.com/documentation/contacts/cncontactstore/enumeratecontacts(with:usingblock:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# enumerateContacts(with:usingBlock:)

*Instance Method*

Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func enumerateContacts(with fetchRequest: CNContactFetchRequest, usingBlock block: (CNContact, UnsafeMutablePointer<ObjCBool>) -> Void) throws
```

## Parameters

- `fetchRequest`: The contact fetch request that specifies the search criteria.
- `block`: Called for each contact matching the fetch request.

## Return Value

[`true`](../../swift/true.md) if enumeration of all contacts matching a contact fetch request executes successfully; otherwise, [`false`](../../swift/false.md).

## Discussion

This method waits until the enumeration is finished. If there are no results, the block is not called and the method returns [`true`](../../swift/true.md).

This method can fetch all contacts without keeping all of them at once in memory, which is expensive.

> **Handling Errors in Swift**
>
> In Swift, this method returns `Void` and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and [About Imported Cocoa Error Parameters](../../swift/about-imported-cocoa-error-parameters.md).

## See Also

### Fetching contacts

- [`unifiedMeContactWithKeys(toFetch:)`](unifiedmecontactwithkeys(tofetch_)~8ae537.md) — Fetches the unified contact that’s the *me* card.
- [`unifiedContact(withIdentifier:keysToFetch:)`](unifiedcontact(withidentifier_keystofetch_)~7262b2.md) — Fetches a unified contact for the specified contact identifier.
- [`unifiedContacts(matching:keysToFetch:)`](unifiedcontacts(matching_keystofetch_)~1b90b2.md) — Fetches all unified contacts matching the specified predicate.
