---
title: "init(label:value:)"
path: /documentation/contacts/cnlabeledvalue/init(label:value:)
url: https://developer.apple.com/documentation/contacts/cnlabeledvalue/init(label:value:)
kind: init
module: Contacts
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+"
---

# init(label:value:)

*Initializer*

Returns a new labeled value identifier.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, visionOS 1.0+, watchOS 2.0+

```swift
init(label: String?, value: ValueType)
```

## Parameters

- `label`: A string value for the label portion of the object, or `nil` if the value doesn’t have a label.
- `value`: A value for the labeled value object. For valid values, see [`CNContact`](../cncontact.md) properties that are arrays of labeled value objects.

## Return Value

A new labeled value object.
