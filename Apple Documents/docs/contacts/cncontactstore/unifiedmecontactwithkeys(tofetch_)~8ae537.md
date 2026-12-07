---
title: "unifiedMeContactWithKeys(toFetch:)"
path: /documentation/contacts/cncontactstore/unifiedmecontactwithkeys(tofetch:)
url: https://developer.apple.com/documentation/contacts/cncontactstore/unifiedmecontactwithkeys(tofetch:)
kind: method
module: Contacts
platforms: "macOS 10.11+"
---

# unifiedMeContactWithKeys(toFetch:)

*Instance Method*

Fetches the unified contact that’s the *me* card.

**Availability:** macOS 10.11+

```swift
func unifiedMeContactWithKeys(toFetch keys: [any CNKeyDescriptor]) throws -> CNContact
```

## Parameters

- `keys`: The properties to fetch in the returned [`CNContact`](../cncontact.md) object.

## Return Value

The unified contact that is the *me* card or `nil` if there isn’t one.

## Discussion

In the user interface, *My Card*  represents the *me* contact. Fetch only the properties your app uses. You can combine contact keys and contact key descriptors together.

To include [`CNContactNoteKey`](../cncontactnotekey.md) in the array of keys in iOS 13 or later or macOS 13 or later, add the [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md) entitlement to your app. The entitlement requires permission from Apple to use, and you can’t publicly distribute your app until you have permission to use it. For more information about adding the entitlement and getting permission, see [`com.apple.developer.contacts.notes`](../../bundleresources/entitlements/com.apple.developer.contacts.notes.md).

## See Also

### Fetching contacts

- [`enumerateContacts(with:usingBlock:)`](enumeratecontacts(with_usingblock_)~6449e2.md) — Returns a Boolean value that indicates whether the enumeration of all contacts matching a contact fetch request executes successfully.
- [`unifiedContact(withIdentifier:keysToFetch:)`](unifiedcontact(withidentifier_keystofetch_)~7262b2.md) — Fetches a unified contact for the specified contact identifier.
- [`unifiedContacts(matching:keysToFetch:)`](unifiedcontacts(matching_keystofetch_)~1b90b2.md) — Fetches all unified contacts matching the specified predicate.
