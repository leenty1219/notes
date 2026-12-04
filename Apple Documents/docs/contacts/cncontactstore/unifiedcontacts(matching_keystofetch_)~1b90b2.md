---
title: "unifiedContacts(matching:keysToFetch:)"
path: /documentation/contacts/cncontactstore/unifiedcontacts(matching:keystofetch:)
url: https://developer.apple.com/documentation/contacts/cncontactstore/unifiedcontacts(matching:keystofetch:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# unifiedContacts(matching:keysToFetch:)

*Instance Method*

Fetches all unified contacts matching the specified predicate.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func unifiedContacts(matching predicate: NSPredicate, keysToFetch keys: [any CNKeyDescriptor]) throws -> [CNContact]
```

## Parameters

- `predicate`: The predicate to match against.
- `keys`: The properties to fetch in the returned [`CNContact`](../cncontact.md) objects. Fetch only the properties that your app uses. You can combine contact keys and contact key descriptors.

## Return Value

An array of [`CNContact`](../cncontact.md) objects matching the predicate.

## Discussion

If the system doesn’t find any matches, this method returns an empty array (or `nil` in case of error). Use only the predicates from the [`CNContact`](../cncontact.md) class predicates. This method doesn’t support compound predicates. Due to unification, the returned contacts may have different identifiers than you specify. To fetch all contacts, use [`enumerateContacts(with:usingBlock:)`](enumeratecontacts(with_usingblock_)~6449e2.md).

To include [`CNContactNoteKey`](../cncontactnotekey.md) in the array of keys in iOS, add the [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md) entitlement to your app. The entitlement requires permission from Apple to use, and you can’t publicly distribute your app until you have permission to use it. For more information about adding the entitlement and getting permission, see [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md).

> **Handling Errors in Swift**
>
> In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and [About Imported Cocoa Error Parameters](../../swift/about-imported-cocoa-error-parameters.md).

## See Also

### Fetching contacts

- [`enumerateContacts(with:usingBlock:)`](enumeratecontacts(with_usingblock_)~6449e2.md) — Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.
- [`unifiedMeContactWithKeys(toFetch:)`](unifiedmecontactwithkeys(tofetch_)~8ae537.md) — Fetches the unified contact that’s the *me* card.
- [`unifiedContact(withIdentifier:keysToFetch:)`](unifiedcontact(withidentifier_keystofetch_)~7262b2.md) — Fetches a unified contact for the specified contact identifier.
