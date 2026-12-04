---
title: "init(keysToFetch:)"
path: /documentation/contacts/cncontactfetchrequest/init(keystofetch:)
url: https://developer.apple.com/documentation/contacts/cncontactfetchrequest/init(keystofetch:)
kind: init
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# init(keysToFetch:)

*Initializer*

Creates a fetch request for the specified keys.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
init(keysToFetch: [any CNKeyDescriptor])
```

## Parameters

- `keysToFetch`: An array of contact property keys and/or key descriptors from contacts objects to be fetched in the returned contacts. For a list of possible keys, see [Contact Keys](../contact-keys.md).

## Return Value

The initialized [`CNContactFetchRequest`](../cncontactfetchrequest.md) instance.

## Discussion

This is the designated initializer for this class. Using `init` raises an exception.

## See Also

### Creating a Fetch Request

- [`CNKeyDescriptor`](../cnkeydescriptor.md) — This protocol is reserved for Contacts framework usage.
