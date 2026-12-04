---
title: "unifiedContact(withIdentifier:keysToFetch:)"
path: /documentation/contacts/cncontactstore/unifiedcontact(withidentifier:keystofetch:)
url: https://developer.apple.com/documentation/contacts/cncontactstore/unifiedcontact(withidentifier:keystofetch:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# unifiedContact(withIdentifier:keysToFetch:)

*Instance Method*

Fetches a unified contact for the specified contact identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func unifiedContact(withIdentifier identifier: String, keysToFetch keys: [any CNKeyDescriptor]) throws -> CNContact
```

## Parameters

- `identifier`: The identifier of the contact to fetch.
- `keys`: The properties to fetch in the returned [`CNContact`](../cncontact.md) object.

## Return Value

A unified contact matching or linked to the identifier.

## Discussion

Due to unification, the returned contact may have a different identifier than you specify. To fetch a batch of contacts by identifiers, use [`predicateForContacts(withIdentifiers:)`](../cncontact/predicateforcontacts(withidentifiers_)~f3ffb8.md) with [`unifiedContacts(matching:keysToFetch:)`](unifiedcontacts(matching_keystofetch_)~1b90b2.md). Fetch only the properties that your app uses. You can combine contact keys and contact key descriptors together.

To include [`CNContactNoteKey`](../cncontactnotekey.md) in the array of keys in iOS, add the [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md) entitlement to your app. The entitlement requires permission from Apple to use, and you can’t publicly distribute your app until you have permission to use it. For more information about adding the entitlement and getting permission, see [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md).

> **Handling Errors in Swift**
>
> In Swift, this method returns a nonoptional result and is marked with the `throws` keyword to indicate that it throws an error in cases of failure. You call this method in a `try` expression and handle any errors in the `catch` clauses of a `do` statement, as described in [Error Handling](https://docs.swift.org/swift-book/LanguageGuide/ErrorHandling.html) in [The Swift Programming Language](https://docs.swift.org/swift-book/) and [About Imported Cocoa Error Parameters](../../swift/about-imported-cocoa-error-parameters.md).

## See Also

### Fetching contacts

- [`enumerateContacts(with:usingBlock:)`](enumeratecontacts(with_usingblock_)~6449e2.md) — Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.
- [`unifiedMeContactWithKeys(toFetch:)`](unifiedmecontactwithkeys(tofetch_)~8ae537.md) — Fetches the unified contact that’s the *me* card.
- [`unifiedContacts(matching:keysToFetch:)`](unifiedcontacts(matching_keystofetch_)~1b90b2.md) — Fetches all unified contacts matching the specified predicate.
