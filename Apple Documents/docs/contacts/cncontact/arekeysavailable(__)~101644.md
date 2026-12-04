---
title: "areKeysAvailable(_:)"
path: /documentation/contacts/cncontact/arekeysavailable(_:)
url: https://developer.apple.com/documentation/contacts/cncontact/arekeysavailable(_:)
kind: method
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# areKeysAvailable(_:)

*Instance Method*

Determines whether all contact property values for the specified keys are fetched.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
func areKeysAvailable(_ keyDescriptors: [any CNKeyDescriptor]) -> Bool
```

## Parameters

- `keyDescriptors`: An array of contact property keys and/or key descriptors from contact objects.

## Return Value

[`true`](../../swift/true.md) if all the values are fetched; otherwise, [`false`](../../swift/false.md).

## Discussion

The [`isKeyAvailable(_:)`](iskeyavailable(__)~459100.md) or [`areKeysAvailable(_:)`](arekeysavailable(__)~101644.md) methods are used where you are not certain of the keys that when fetched. If this method returns [`false`](../../swift/false.md), refetch the contact using the contact identifier and the keys you want to fetch. Accessing a property that was not fetched will throw an [`CNContactPropertyNotFetchedExceptionName`](../cncontactpropertynotfetchedexceptionname.md) exception.

## See Also

### Checking the Availability of Data

- [`isKeyAvailable(_:)`](iskeyavailable(__)~459100.md) — Determines whether the contact property value for the specified key is fetched.
